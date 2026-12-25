//! Recette du moteur sur de vrais fichiers.
#![allow(clippy::unwrap_used)]
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::Path;

use bouture::engine::{family::PruneError, sample, scan};

fn scan(root: &Path) -> scan::Report {
    scan::run(root, &scan::Progress::default()).unwrap()
}

fn docx(path: &Path, paragraphs: &[&str], image: Option<&[u8]>) {
    let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    z.start_file("word/document.xml", o).unwrap();
    let body: String = paragraphs.iter().map(|p| format!("<w:p><w:r><w:t>{p}</w:t></w:r></w:p>")).collect();
    write!(z, "<w:document>{body}</w:document>").unwrap();
    if let Some(i) = image {
        z.start_file("word/media/image1.png", o).unwrap();
        z.write_all(i).unwrap();
    }
    z.finish().unwrap();
}

const LONG: [&str; 3] = [
    "Notre association souhaite transformer la friche située derrière la gare en verger.",
    "Le terrain mesure environ six cents mètres carrés et reçoit le soleil le matin.",
    "Nous espérons ouvrir au public le premier samedi de mai avec tous les voisins.",
];

#[test]
fn exemple_familles_filiation_et_tri() {
    let dir = tempfile::tempdir().unwrap();
    sample::write_into(dir.path()).unwrap();
    let r = scan(dir.path());
    assert_eq!(r.families.iter().map(|f| f.docs.len()).collect::<Vec<_>>(), [7, 2]);
    let f = &r.families[0];
    assert_eq!(f.docs[f.latest()].name(), "jardin_partagé_FINAL.txt");
    assert_eq!(f.parent[0], None);
    let at = |n: &str| f.docs.iter().position(|d| d.name() == n).unwrap();
    assert_eq!(f.counts(at("jardin_partagé_v2_ruches.txt")), (2, 0));
    assert_eq!(f.counts(at("jardin_partagé_v3_outils.txt")), (1, 0));
    let mut names: Vec<_> = f.superfluous().into_iter().map(|i| f.docs[i].name()).collect();
    names.sort();
    assert_eq!(
        names,
        ["jardin_partagé.txt", "jardin_partagé_v2 - Copie.txt", "jardin_partagé_v2.txt", "jardin_partagé_v3.txt"]
    );
    let harvest = f.harvest().unwrap();
    assert!(harvest.contains("ruches") && harvest.contains("quincaillerie") && !harvest.contains("4 200"));
    assert!(r.families[1].harvest().unwrap().contains("cacahuète"));
}

/// Propriété centrale : après un tri, l'union des copies gardées contient tout ce qui a été lu.
#[test]
fn le_tri_ne_perd_jamais_un_passage() {
    let mut seed = 7u64;
    let mut rnd = move |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..25 {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..8 {
            let mut t = LONG.join("\n");
            for s in 0..6 {
                if rnd(2) == 0 {
                    t.push_str(&format!("\nVoici la remarque particulière numéro {s} sur ce projet commun."));
                }
            }
            fs::write(dir.path().join(format!("n{i}.txt")), t).unwrap();
        }
        let r = scan(dir.path());
        assert_eq!(r.families.len(), 1);
        let f = &r.families[0];
        let out = f.superfluous();
        assert!(!out.contains(&f.latest()));
        let kept: HashSet<_> = (0..f.docs.len())
            .filter(|i| !out.contains(i))
            .flat_map(|i| f.docs[i].passages.iter().map(|p| p.key))
            .collect();
        assert!(f.docs.iter().flat_map(|d| &d.passages).all(|p| kept.contains(&p.key)));
        assert!(f.check(&out, false).is_ok());
    }
}

#[test]
fn une_image_unique_empeche_le_tri() {
    let dir = tempfile::tempdir().unwrap();
    docx(&dir.path().join("a.docx"), &LONG, Some(b"image A"));
    docx(&dir.path().join("b.docx"), &LONG, None);
    let r = scan(dir.path());
    let f = &r.families[0];
    let a = f.docs.iter().position(|d| d.name() == "a.docx").unwrap();
    assert_eq!(f.counts(a), (1, 0));
    assert!(!f.superfluous().contains(&a));
}

#[test]
fn formats_differents_meme_famille() {
    let dir = tempfile::tempdir().unwrap();
    docx(&dir.path().join("lettre.docx"), &LONG, None);
    fs::write(dir.path().join("lettre.txt"), LONG.join("\n")).unwrap();
    assert_eq!(scan(dir.path()).families[0].docs.len(), 2);
}

#[test]
fn refuse_si_un_fichier_a_change() {
    let dir = tempfile::tempdir().unwrap();
    sample::write_into(dir.path()).unwrap();
    let r = scan(dir.path());
    let f = &r.families[0];
    fs::write(&f.docs[f.latest()].path, "vide").unwrap();
    let (gone, err) = f.discard(&f.superfluous(), false, |_| panic!("ne doit rien envoyer"));
    assert!(gone.is_empty() && matches!(err, Some(PruneError::Changed(_))));
}

#[test]
fn refuse_une_perte_non_acceptee() {
    let dir = tempfile::tempdir().unwrap();
    sample::write_into(dir.path()).unwrap();
    let r = scan(dir.path());
    let f = &r.families[0];
    let all: Vec<usize> = (0..f.docs.len()).collect();
    assert!(matches!(f.check(&all, false), Err(PruneError::WouldLose)));
}

#[test]
fn fichiers_abimes_signales_sans_panique() {
    let dir = tempfile::tempdir().unwrap();
    for (n, b) in [("a.pdf", &b"%PDF-1.4 casse"[..]), ("b.docx", b"PK pas un zip"), ("c.txt", b""), ("d.doc", b"x")] {
        fs::write(dir.path().join(n), b).unwrap();
    }
    let r = scan(dir.path());
    assert_eq!((r.read, r.unread.len()), (0, 4));
}

#[test]
fn documents_sans_rapport_restent_separes() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), LONG.join("\n")).unwrap();
    fs::write(
        dir.path().join("b.txt"),
        "Couper la courge en gros morceaux puis la faire revenir dix minutes avec deux oignons et du laurier.",
    )
    .unwrap();
    assert!(scan(dir.path()).families.is_empty());
}
