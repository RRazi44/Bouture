//! Parcours d'un dossier et lecture parallèle des documents.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::SystemTime;

use rayon::prelude::*;
use walkdir::{DirEntry, WalkDir};

use super::extract::{self, EXTENSIONS, Passage};
use super::family::{self, Family};

const MAX_FILE: u64 = 80 << 20;
const MAX_FILES: usize = 20_000;
const SKIPPED_DIRS: &[&str] = &["node_modules", "appdata", "$recycle.bin", "windows", "target", "__pycache__"];
const OLD_FORMATS: &[&str] = &["doc", "xls", "ppt"];

#[derive(Debug, Default)]
pub struct Progress {
    pub found: AtomicUsize,
    pub read: AtomicUsize,
    pub cancel: AtomicBool,
}

/// État du fichier sur le disque, relu avant toute suppression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub modified: SystemTime,
}

impl Stamp {
    pub fn of(path: &Path) -> std::io::Result<Self> {
        let m = std::fs::metadata(path)?;
        Ok(Self { size: m.len(), modified: m.modified()? })
    }
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub path: PathBuf,
    pub stamp: Stamp,
    /// Date inscrite dans le document, à défaut celle du disque.
    pub date: SystemTime,
    pub passages: Vec<Passage>,
}

impl Doc {
    pub fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub families: Vec<Family>,
    pub read: usize,
    /// Fichiers non analysés, avec la raison.
    pub unread: Vec<(PathBuf, String)>,
    /// Le dossier contenait plus de documents que la limite.
    pub truncated: bool,
}

/// Analyse `root`. Renvoie `None` si l'utilisateur a annulé.
pub fn run(root: &Path, progress: &Progress) -> Option<Report> {
    let mut report = Report::default();
    let mut todo = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_entry(visible) {
        if progress.cancel.load(Ordering::Relaxed) {
            return None;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                let path = e.path().unwrap_or(root).to_owned();
                report.unread.push((path, "dossier inaccessible".into()));
                continue;
            }
        };
        if !entry.file_type().is_file() || entry.file_name().to_string_lossy().starts_with("~$") {
            continue;
        }
        let ext = entry.path().extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if OLD_FORMATS.contains(&ext.as_str()) {
            report.unread.push((entry.into_path(), "ancien format Office".into()));
            continue;
        }
        if !EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        if todo.len() == MAX_FILES {
            report.truncated = true;
            break;
        }
        progress.found.fetch_add(1, Ordering::Relaxed);
        todo.push(entry.into_path());
    }

    let results: Vec<_> = todo
        .into_par_iter()
        .map(|path| {
            if progress.cancel.load(Ordering::Relaxed) {
                return None;
            }
            let r = load(&path).map_err(|e| (path, e));
            progress.read.fetch_add(1, Ordering::Relaxed);
            Some(r)
        })
        .collect();
    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }
    let mut docs = Vec::new();
    for r in results.into_iter().flatten() {
        match r {
            Ok(d) => docs.push(d),
            Err(e) => report.unread.push(e),
        }
    }
    report.read = docs.len();
    report.families = family::group(docs);
    Some(report)
}

fn visible(e: &DirEntry) -> bool {
    if e.depth() == 0 || !e.file_type().is_dir() {
        return true;
    }
    let name = e.file_name().to_string_lossy().to_lowercase();
    !name.starts_with('.') && !SKIPPED_DIRS.contains(&name.as_str())
}

fn load(path: &Path) -> Result<Doc, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if online_only(&meta) {
        return Err("disponible en ligne seulement".into());
    }
    if meta.len() > MAX_FILE {
        return Err("fichier trop volumineux".into());
    }
    let stamp = Stamp::of(path).map_err(|e| e.to_string())?;
    let content = extract::read(path).map_err(|e| e.to_string())?;
    let date = content.modified.as_deref().and_then(parse_date).unwrap_or(stamp.modified);
    Ok(Doc { path: path.to_owned(), stamp, date, passages: content.passages })
}

fn parse_date(s: &str) -> Option<SystemTime> {
    if let Ok(d) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(d.into());
    }
    let naive = s.parse::<chrono::NaiveDateTime>().ok()?;
    naive.and_local_timezone(chrono::Local).earliest().map(Into::into)
}

#[cfg(windows)]
fn online_only(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    meta.file_attributes() & (OFFLINE | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(not(windows))]
fn online_only(_: &std::fs::Metadata) -> bool {
    false
}
