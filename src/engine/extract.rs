//! Lecture d'un fichier et découpage en passages comparables.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Read};
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::Event;
use unicode_normalization::UnicodeNormalization;

/// Extensions lues par Bouture.
pub const EXTENSIONS: &[&str] = &["docx", "docm", "odt", "pptx", "xlsx", "pdf", "rtf", "txt", "md", "csv", "tex"];

const MAX_ENTRY: u64 = 64 << 20;
const MAX_TEXT: usize = 4 << 20;

#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    #[error("fichier inaccessible : {0}")]
    Io(#[from] std::io::Error),
    #[error("archive illisible : {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("contenu XML illisible : {0}")]
    Xml(String),
    #[error("PDF illisible : {0}")]
    Pdf(String),
    #[error("aucun texte trouvé")]
    Empty,
    #[error("contenu trop volumineux")]
    TooLarge,
    #[error("format non pris en charge")]
    Unsupported,
}

/// Empreinte de 128 bits du contenu normalisé d'un passage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key(u64, u64);

impl Key {
    fn of(kind: u8, bytes: &[u8]) -> Self {
        let run = |salt: u64| {
            let mut h = DefaultHasher::new();
            (salt, kind).hash(&mut h);
            bytes.hash(&mut h);
            h.finish()
        };
        Self(run(0x626f), run(0x7574))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// Image ou objet incorporé, comparé octet par octet.
    Media,
}

#[derive(Clone, Debug)]
pub struct Passage {
    pub text: String,
    pub key: Key,
    pub kind: Kind,
}

#[derive(Debug, Default)]
pub struct Content {
    pub passages: Vec<Passage>,
    /// Date de modification inscrite dans le document, plus fiable que celle du disque.
    pub modified: Option<String>,
}

/// Morceau de document avant découpage.
#[derive(Debug, PartialEq)]
enum Unit {
    Paragraph(String),
    Row(String),
    Media(String, Key),
}

/// Lit `path` et renvoie ses passages.
pub fn read(path: &Path) -> Result<Content, ExtractError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
    let bytes = std::fs::read(path)?;
    let (units, modified) = match ext.as_str() {
        "docx" | "docm" | "odt" | "pptx" | "xlsx" => read_zip(&bytes, &ext)?,
        "pdf" => (read_pdf(bytes)?, None),
        "rtf" => (read_rtf(&bytes), None),
        "csv" => (lines(&decode(&bytes)).map(Unit::Row).collect(), None),
        "txt" | "md" | "tex" => (lines(&decode(&bytes)).map(Unit::Paragraph).collect(), None),
        _ => return Err(ExtractError::Unsupported),
    };
    let passages = split(units)?;
    if passages.is_empty() {
        return Err(ExtractError::Empty);
    }
    Ok(Content { passages, modified })
}

fn lines(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines().map(str::to_owned)
}

fn decode(bytes: &[u8]) -> String {
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        return enc.decode(&bytes[bom..]).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// Espaces, apostrophes et guillemets unifiés ; casse et ponctuation conservées.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(word.nfc().filter(|c| !matches!(c, '\u{ad}' | '\u{200b}' | '\u{feff}')).map(|c| match c {
            '’' | '‘' => '\'',
            '“' | '”' => '"',
            c => c,
        }));
    }
    out.trim().to_owned()
}

fn split(units: Vec<Unit>) -> Result<Vec<Passage>, ExtractError> {
    let mut out: Vec<Passage> = Vec::new();
    let mut previous = String::new();
    let mut size = 0;
    for unit in units {
        let (texts, row) = match unit {
            Unit::Media(text, key) => {
                out.push(Passage { text, key, kind: Kind::Media });
                continue;
            }
            Unit::Row(t) => (vec![t], true),
            Unit::Paragraph(t) => (sentences(&t), false),
        };
        for text in texts {
            let norm = normalize(&text);
            if !norm.chars().any(char::is_alphanumeric) {
                continue;
            }
            size += norm.len();
            if size > MAX_TEXT {
                return Err(ExtractError::TooLarge);
            }
            // Un « 15 » isolé ne prouve rien : il ne vaut qu'avec ce qui le précède.
            let fragile = !row && norm.split(' ').count() <= 3 && norm.chars().any(|c| c.is_ascii_digit());
            let key = if fragile {
                Key::of(1, format!("{previous}\n{norm}").as_bytes())
            } else {
                Key::of(0, norm.as_bytes())
            };
            out.push(Passage { text: norm.clone(), key, kind: Kind::Text });
            previous = norm;
        }
    }
    Ok(out)
}

/// Découpe un paragraphe en phrases, sans couper après une abréviation courte (« M. Durand »).
fn sentences(par: &str) -> Vec<String> {
    let chars: Vec<char> = par.chars().collect();
    let (mut out, mut start, mut i) = (Vec::new(), 0, 0);
    while i < chars.len() {
        if matches!(chars[i], '.' | '!' | '?' | '…') {
            let mut end = i + 1;
            while end < chars.len() && matches!(chars[end], '.' | '!' | '?' | '…' | '"' | '»' | ')' | '”') {
                end += 1;
            }
            // En français, une espace précède le guillemet fermant.
            if end + 1 < chars.len() && chars[end].is_whitespace() && chars[end + 1] == '»' {
                end += 2;
            }
            let word = chars[start..i].iter().rev().take_while(|c| c.is_alphanumeric()).count();
            let next = chars[end..].iter().position(|c| !c.is_whitespace());
            let breaks = next.is_some_and(|gap| {
                let c = chars[end + gap];
                gap > 0 && (c.is_uppercase() || c.is_ascii_digit() || matches!(c, '«' | '"' | '“' | '-' | '–'))
            });
            if breaks && (chars[i] != '.' || word > 2) {
                out.push(chars[start..end].iter().collect());
                start = end;
            }
            i = end;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        out.push(chars[start..].iter().collect());
    }
    out
}

// ---------- Formats compressés (Office, OpenDocument) ----------

fn read_zip(bytes: &[u8], ext: &str) -> Result<(Vec<Unit>, Option<String>), ExtractError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut names: Vec<String> =
        zip.file_names().map(|n| n.map(std::borrow::Cow::into_owned)).collect::<Result<_, _>>()?;
    names.sort_by_key(|n| (n.len(), n.clone())); // slide2 avant slide10
    let mut get = |name: &str| -> Result<Vec<u8>, ExtractError> {
        let mut buf = Vec::new();
        zip.by_name(name)?.take(MAX_ENTRY + 1).read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_ENTRY {
            return Err(ExtractError::TooLarge);
        }
        Ok(buf)
    };

    let mut units = Vec::new();
    let is_text = |n: &str| match ext {
        "odt" => n == "content.xml",
        "pptx" => {
            n.ends_with(".xml")
                && ["ppt/slides/slide", "ppt/notesSlides/notesSlide", "ppt/comments/", "ppt/diagrams/data"]
                    .iter()
                    .any(|p| n.starts_with(p))
        }
        "xlsx" => n.ends_with(".xml") && (n.starts_with("xl/comments") || n.starts_with("xl/drawings/drawing")),
        _ => {
            n.ends_with(".xml")
                && ["document", "footnotes", "endnotes", "comments.", "header", "footer", "diagrams/data"]
                    .iter()
                    .any(|p| n.strip_prefix("word/").is_some_and(|r| r.starts_with(p)))
        }
    };

    if ext == "xlsx" {
        let shared = match names.iter().find(|n| *n == "xl/sharedStrings.xml") {
            Some(n) => shared_strings(&get(n)?)?,
            None => Vec::new(),
        };
        for n in names.iter().filter(|n| n.starts_with("xl/worksheets/sheet")) {
            sheet_rows(&get(n)?, &shared, &mut units)?;
        }
    }
    for n in names.iter().filter(|n| is_text(n)) {
        xml_units(&get(n)?, ext == "odt", &mut units)?;
    }
    for n in &names {
        let embedded = ["/media/", "/embeddings/", "/charts/chart"].iter().any(|p| n.contains(p))
            || (ext == "odt" && n.starts_with("Pictures/"));
        if embedded && !n.ends_with('/') {
            let short = n.rsplit('/').next().unwrap_or(n);
            units.push(Unit::Media(format!("Image ou objet : {short}"), Key::of(2, &get(n)?)));
        }
    }

    let meta = if ext == "odt" { "meta.xml" } else { "docProps/core.xml" };
    let modified = match names.iter().find(|n| *n == meta) {
        Some(n) => tag_text(&get(n)?, if ext == "odt" { "date" } else { "modified" }),
        None => None,
    };
    Ok((units, modified))
}

fn local(name: &str) -> &[u8] {
    name.rsplit(':').next().unwrap_or(name).as_bytes()
}

fn xml_err(e: impl std::fmt::Display) -> ExtractError {
    ExtractError::Xml(e.to_string())
}

/// Évènements XML réduits à ce dont les extracteurs ont besoin.
enum Node<'a> {
    Open(&'a [u8], HashMap<String, String>),
    Close(&'a [u8]),
    Text(String),
}

fn walk(xml: &[u8], mut f: impl FnMut(Node<'_>)) -> Result<(), ExtractError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let attrs = |e: &quick_xml::events::BytesStart<'_>| {
        e.attributes()
            .flatten()
            .map(|a| (String::from_utf8_lossy(local(a.key.as_ref())).into_owned(), a.value.to_string()))
            .collect()
    };
    loop {
        match reader.read_event_into(&mut buf).map_err(xml_err)? {
            Event::Start(e) => f(Node::Open(local(e.name().as_ref()), attrs(&e))),
            Event::Empty(e) => {
                f(Node::Open(local(e.name().as_ref()), attrs(&e)));
                f(Node::Close(local(e.name().as_ref())));
            }
            Event::End(e) => f(Node::Close(local(e.name().as_ref()))),
            Event::Text(t) => f(Node::Text(t.to_string())),
            Event::CData(t) => f(Node::Text(t.to_string())),
            Event::GeneralRef(r) => {
                let c = match r.resolve_char_ref().map_err(xml_err)? {
                    Some(c) => c,
                    None => match &r[..] {
                        "amp" => '&',
                        "lt" => '<',
                        "gt" => '>',
                        "quot" => '"',
                        "apos" => '\'',
                        _ => ' ',
                    },
                };
                f(Node::Text(c.to_string()));
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
        buf.clear();
    }
}

fn xml_units(xml: &[u8], odt: bool, out: &mut Vec<Unit>) -> Result<(), ExtractError> {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut in_text, mut fallback) = (0usize, 0usize);
    walk(xml, |node| match node {
        Node::Open(b"Fallback", _) => fallback += 1,
        Node::Close(b"Fallback") => fallback = fallback.saturating_sub(1),
        _ if fallback > 0 => {}
        Node::Open(b"p", _) => paragraphs.push(String::new()),
        Node::Open(b"h", _) if odt => paragraphs.push(String::new()),
        Node::Open(b"tr" | b"table-row", _) => rows.push(Vec::new()),
        Node::Open(b"t" | b"text", _) => in_text += 1,
        Node::Open(b"tab" | b"br" | b"cr" | b"s" | b"line-break", _) => {
            if let Some(p) = paragraphs.last_mut() {
                p.push(' ');
            }
        }
        Node::Open(..) => {}
        Node::Text(t) => {
            if odt || in_text > 0 {
                if let Some(p) = paragraphs.last_mut() {
                    p.push_str(&t);
                } else if !odt {
                    // Commentaires d'Excel et assimilés : texte sans paragraphe.
                    out.push(Unit::Paragraph(t));
                }
            }
        }
        Node::Close(b"t" | b"text") => in_text = in_text.saturating_sub(1),
        Node::Close(tag @ (b"p" | b"h")) if tag == b"p" || odt => {
            let Some(p) = paragraphs.pop().filter(|p| !p.trim().is_empty()) else { return };
            match rows.last_mut() {
                Some(row) => row.push(p),
                None => out.push(Unit::Paragraph(p)),
            }
        }
        Node::Close(b"tr" | b"table-row") => {
            let Some(row) = rows.pop().filter(|r| !r.is_empty()) else { return };
            let text = row.join(" | ");
            match rows.last_mut() {
                Some(outer) => outer.push(text),
                None => out.push(Unit::Row(text)),
            }
        }
        Node::Close(_) => {}
    })
}

fn shared_strings(xml: &[u8]) -> Result<Vec<String>, ExtractError> {
    let (mut out, mut cur, mut in_t, mut phonetic) = (Vec::new(), String::new(), false, false);
    walk(xml, |n| match n {
        Node::Open(b"si", _) => cur.clear(),
        Node::Open(b"rPh", _) => phonetic = true,
        Node::Close(b"rPh") => phonetic = false,
        Node::Open(b"t", _) => in_t = true,
        Node::Close(b"t") => in_t = false,
        Node::Text(t) if in_t && !phonetic => cur.push_str(&t),
        Node::Close(b"si") => out.push(std::mem::take(&mut cur)),
        _ => {}
    })?;
    Ok(out)
}

fn sheet_rows(xml: &[u8], shared: &[String], out: &mut Vec<Unit>) -> Result<(), ExtractError> {
    let mut row: Vec<String> = Vec::new();
    let (mut kind, mut value, mut formula) = (String::new(), String::new(), String::new());
    let mut target = 0u8;
    walk(xml, |n| match n {
        Node::Open(b"row", _) => row.clear(),
        Node::Open(b"c", a) => {
            kind = a.get("t").cloned().unwrap_or_default();
            value.clear();
            formula.clear();
        }
        Node::Open(b"v" | b"t", _) => target = 1,
        Node::Open(b"f", _) => target = 2,
        Node::Close(b"v" | b"t" | b"f") => target = 0,
        Node::Text(t) if target == 1 => value.push_str(&t),
        Node::Text(t) if target == 2 => formula.push_str(&t),
        Node::Close(b"c") => {
            let mut shown = if kind == "s" {
                value.trim().parse::<usize>().ok().and_then(|i| shared.get(i)).cloned().unwrap_or_default()
            } else {
                value.clone()
            };
            if !formula.is_empty() {
                shown = format!("{shown} (={formula})");
            }
            if !shown.trim().is_empty() {
                row.push(shown);
            }
        }
        Node::Close(b"row") if !row.is_empty() => out.push(Unit::Row(row.join(" | "))),
        _ => {}
    })
}

fn tag_text(xml: &[u8], tag: &str) -> Option<String> {
    let (mut inside, mut text) = (false, String::new());
    walk(xml, |n| match n {
        Node::Open(t, _) if t == tag.as_bytes() => inside = true,
        Node::Close(t) if t == tag.as_bytes() => inside = false,
        Node::Text(t) if inside => text.push_str(&t),
        _ => {}
    })
    .ok()?;
    (!text.is_empty()).then_some(text)
}

// ---------- PDF ----------

fn read_pdf(bytes: Vec<u8>) -> Result<Vec<Unit>, ExtractError> {
    // La bibliothèque peut paniquer sur un PDF mal formé : l'échec reste limité à ce fichier.
    std::panic::catch_unwind(move || {
        use pdf_extract::{Document, Object};
        let doc = Document::load_mem(&bytes).map_err(|e| ExtractError::Pdf(e.to_string()))?;
        let mut text = String::new();
        let mut output = pdf_extract::PlainTextOutput::new(&mut text);
        pdf_extract::output_doc(&doc, &mut output).map_err(|e| ExtractError::Pdf(e.to_string()))?;
        let mut units: Vec<Unit> =
            text.split("\n\n").map(|p| Unit::Paragraph(p.split_whitespace().collect::<Vec<_>>().join(" "))).collect();
        if !text.chars().any(char::is_alphanumeric) {
            return Err(ExtractError::Empty); // PDF numérisé
        }
        for (id, obj) in &doc.objects {
            if let Object::Stream(s) = obj
                && s.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image")
            {
                units.push(Unit::Media(format!("Image : objet {}", id.0), Key::of(2, &s.content)));
            }
        }
        Ok(units)
    })
    .unwrap_or_else(|_| Err(ExtractError::Pdf("structure inattendue".into())))
}

// ---------- RTF ----------

fn read_rtf(b: &[u8]) -> Vec<Unit> {
    #[derive(Clone, Copy)]
    struct Group {
        skip: bool,
        pict: bool,
        uc: usize,
    }
    let mut group = Group { skip: false, pict: false, uc: 1 };
    let mut stack = Vec::new();
    let (mut out, mut par, mut pict) = (Vec::new(), String::new(), Vec::new());
    let (mut i, mut pending, mut eat) = (0, Vec::<u8>::new(), 0usize);
    let flush = |pending: &mut Vec<u8>, par: &mut String| {
        if !pending.is_empty() {
            par.push_str(&encoding_rs::WINDOWS_1252.decode(pending).0);
            pending.clear();
        }
    };
    let mut row = false;
    while i < b.len() {
        let c = b[i];
        i += 1;
        match c {
            b'{' => stack.push(group),
            b'}' => {
                if group.pict && !pict.is_empty() {
                    out.push(Unit::Media("Image".into(), Key::of(2, &pict)));
                    pict.clear();
                }
                group = stack.pop().unwrap_or(group);
            }
            b'\\' if i < b.len() && b[i].is_ascii_alphabetic() => {
                let s = i;
                while i < b.len() && b[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word = &b[s..i];
                let n = i;
                if i < b.len() && b[i] == b'-' {
                    i += 1;
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                let num: Option<i64> = std::str::from_utf8(&b[n..i]).ok().and_then(|s| s.parse().ok());
                if i < b.len() && b[i] == b' ' {
                    i += 1;
                }
                match word {
                    b"fonttbl" | b"colortbl" | b"stylesheet" | b"info" | b"listtable" | b"generator" => {
                        group.skip = true;
                    }
                    b"pict" => group.pict = true,
                    b"uc" => group.uc = num.and_then(|n| usize::try_from(n).ok()).unwrap_or(1),
                    b"bin" => i = b.len().min(i + num.and_then(|n| usize::try_from(n).ok()).unwrap_or(0)),
                    _ if group.skip || group.pict => {}
                    b"par" | b"sect" | b"page" | b"row" => {
                        flush(&mut pending, &mut par);
                        let text = std::mem::take(&mut par);
                        let text = text.trim_end_matches([' ', '|']).to_owned();
                        out.push(if row { Unit::Row(text) } else { Unit::Paragraph(text) });
                        row = false;
                    }
                    b"cell" => {
                        flush(&mut pending, &mut par);
                        par.push_str(" | ");
                        row = true;
                    }
                    b"tab" | b"line" => pending.push(b' '),
                    b"u" => {
                        flush(&mut pending, &mut par);
                        let code = num.unwrap_or(32);
                        let code = if code < 0 { code + 65536 } else { code };
                        par.push(u32::try_from(code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'));
                        eat = group.uc;
                    }
                    b"rquote" | b"lquote" => pending.push(b'\''),
                    b"ldblquote" | b"rdblquote" => pending.push(b'"'),
                    b"endash" => pending.push(0x96),
                    b"emdash" => pending.push(0x97),
                    _ => {}
                }
            }
            b'\\' if i < b.len() => {
                let c = b[i];
                i += 1;
                match c {
                    b'*' => group.skip = true,
                    b'\'' if i + 2 <= b.len() => {
                        let hex = std::str::from_utf8(&b[i..i + 2]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                        i += 2;
                        if eat > 0 {
                            eat -= 1;
                        } else if let Some(h) = hex.filter(|_| !group.skip) {
                            pending.push(h);
                        }
                    }
                    b'~' => pending.push(b' '),
                    b'\\' | b'{' | b'}' if !group.skip => pending.push(c),
                    _ => {}
                }
            }
            b'\r' | b'\n' => {}
            _ if group.pict && !group.skip => pict.push(c),
            _ if group.skip => {}
            _ if eat > 0 => eat -= 1,
            _ => pending.push(c),
        }
    }
    flush(&mut pending, &mut par);
    out.push(Unit::Paragraph(par));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(units: Vec<Unit>) -> Vec<String> {
        split(units).expect("découpage").into_iter().map(|p| p.text).collect()
    }

    #[test]
    fn coupe_les_phrases_sauf_abreviations() {
        assert_eq!(
            sentences("M. Durand arrive à 9.30 h. Il repart ! « Déjà ? » Oui."),
            ["M. Durand arrive à 9.30 h. Il repart !", " « Déjà ? »", " Oui."]
        );
    }

    #[test]
    fn un_nombre_isole_garde_son_contexte() {
        let a = split(vec![Unit::Paragraph("Adultes".into()), Unit::Paragraph("15".into())]).expect("a");
        let b = split(vec![Unit::Paragraph("Enfants".into()), Unit::Paragraph("15".into())]).expect("b");
        assert_ne!(a[1].key, b[1].key);
    }

    #[test]
    fn docx_paragraphes_tableaux_et_entites() {
        let xml = br#"<w:document><w:p><w:r><w:t>Caf</w:t></w:r><w:r><w:t>&#233; &amp; th&#xE9;</w:t></w:r></w:p>
            <w:tbl><w:tr><w:tc><w:p><w:t>Prix</w:t></w:p></w:tc><w:tc><w:p><w:t>15</w:t></w:p></w:tc></w:tr></w:tbl></w:document>"#;
        let mut u = Vec::new();
        xml_units(xml, false, &mut u).expect("xml");
        assert_eq!(texts(u), ["Café & thé", "Prix | 15"]);
    }

    #[test]
    fn xml_tronque_est_une_erreur_ou_vide_mais_pas_une_panique() {
        let mut u = Vec::new();
        let _ = xml_units(b"<w:p><w:t>abc</w:p", false, &mut u);
    }

    #[test]
    fn excel_lignes_et_formules() {
        let shared = shared_strings(b"<sst><si><t>Total</t></si></sst>").expect("sst");
        let mut u = Vec::new();
        sheet_rows(
            br#"<sheetData><row><c t="s"><v>0</v></c><c><f>A1+1</f><v>7</v></c></row></sheetData>"#,
            &shared,
            &mut u,
        )
        .expect("feuille");
        assert_eq!(texts(u), ["Total | 7 (=A1+1)"]);
    }

    #[test]
    fn rtf_accents_et_unicode() {
        let r = br"{\rtf1{\fonttbl{\f0 Arial;}}\f0 D\'e9j\'e0 vu \u8364?\par Suite}";
        assert_eq!(texts(read_rtf(r)), ["Déjà vu €", "Suite"]);
    }

    #[test]
    fn texte_ancien_windows() {
        assert_eq!(decode(b"\xe9t\xe9"), "été");
    }
}
