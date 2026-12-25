//! Regroupement des copies, filiation et passages uniques.
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

use rayon::prelude::*;

use super::extract::{Key, Kind, Passage};
use super::scan::{Doc, Stamp};

/// Part du plus court document qui doit se retrouver dans l'autre.
const SAME_FAMILY: f32 = 0.5;
/// Ressemblance à partir de laquelle deux phrases sont deux formulations de la même.
const REWORDED: f32 = 0.6;
/// Un triplet de mots présent dans plus de documents que cela est une formule toute faite.
const MAX_SPREAD: usize = 60;
/// Au-delà, on ne cherche plus de reformulation : les passages sont tous dits uniques.
const MAX_LOOKUPS: usize = 400;

/// Passage que les autres copies ne contiennent pas à l'identique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub passage: usize,
    /// Copie et passage qui disent presque la même chose.
    pub near: Option<(usize, usize)>,
}

#[derive(Debug)]
pub struct Family {
    pub name: String,
    /// De la plus ancienne à la plus récente.
    pub docs: Vec<Doc>,
    pub parent: Vec<Option<usize>>,
    pub losses: Vec<Vec<Loss>>,
}

#[derive(Debug, thiserror::Error)]
pub enum PruneError {
    #[error("« {0} » a changé depuis l'analyse. Relancez l'analyse avant de trier.")]
    Changed(String),
    #[error("Cette sélection ferait disparaître du contenu. Relancez l'analyse.")]
    WouldLose,
    #[error("Windows n'a pas pu mettre « {0} » à la corbeille. {1}")]
    Trash(String, String),
}

impl Family {
    fn new(mut docs: Vec<Doc>) -> Self {
        docs.sort_by_cached_key(|d| (d.date, d.name().chars().count(), d.path.clone()));
        let sets: Vec<HashSet<u64>> = docs.iter().map(|d| shingles(&d.passages)).collect();
        let parent = (0..docs.len())
            .map(|i| {
                // À ressemblance égale, l'exemplaire le plus ancien est l'original.
                (0..i).rev().max_by(|&a, &b| jaccard(&sets[i], &sets[a]).total_cmp(&jaccard(&sets[i], &sets[b])))
            })
            .collect();
        let name = docs.last().map(|d| clean_name(&d.path)).unwrap_or_default();
        let mut family = Self { name, docs, parent, losses: Vec::new() };
        family.refresh_losses();
        family
    }

    /// Indice de la copie la plus récente.
    pub fn latest(&self) -> usize {
        self.docs.len().saturating_sub(1)
    }

    fn refresh_losses(&mut self) {
        self.losses = (0..self.docs.len())
            .into_par_iter()
            .map(|i| {
                let others: Vec<usize> = (0..self.docs.len()).filter(|&j| j != i).collect();
                self.missing(i, &others)
            })
            .collect();
    }

    /// Passages de `doc` absents de toutes les copies `others`.
    pub fn missing(&self, doc: usize, others: &[usize]) -> Vec<Loss> {
        let known: HashSet<Key> = others.iter().flat_map(|&j| self.docs[j].passages.iter().map(|p| p.key)).collect();
        let mut seen = HashSet::new();
        let absent: Vec<usize> = (0..self.docs[doc].passages.len())
            .filter(|&p| {
                let key = self.docs[doc].passages[p].key;
                !known.contains(&key) && seen.insert(key)
            })
            .collect();
        if absent.is_empty() {
            return Vec::new();
        }
        // Une reformulation remplace une phrase : celle-ci n'est donc pas aussi dans `doc`.
        let own: HashSet<Key> = self.docs[doc].passages.iter().map(|p| p.key).collect();
        let mut candidates = Vec::new();
        let mut done = HashSet::new();
        for &j in others.iter().rev() {
            for (q, p) in self.docs[j].passages.iter().enumerate() {
                if p.kind == Kind::Text && !own.contains(&p.key) && done.insert(p.key) {
                    candidates.push((j, q, words(&p.text)));
                }
            }
        }
        absent
            .into_iter()
            .enumerate()
            .map(|(rank, passage)| {
                let p = &self.docs[doc].passages[passage];
                let near = if rank < MAX_LOOKUPS && p.kind == Kind::Text {
                    let mine = words(&p.text);
                    candidates
                        .iter()
                        .map(|(j, q, w)| (dice(&mine, w), (*j, *q)))
                        .filter(|(s, _)| *s >= REWORDED)
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .map(|(_, at)| at)
                } else {
                    None
                };
                Loss { passage, near }
            })
            .collect()
    }

    /// Nombre de passages (introuvables ailleurs, formulés autrement).
    pub fn counts(&self, doc: usize) -> (usize, usize) {
        let near = self.losses[doc].iter().filter(|l| l.near.is_some()).count();
        (self.losses[doc].len() - near, near)
    }

    /// Copies que l'on peut retirer ensemble sans perdre aucun passage lu.
    pub fn superfluous(&self) -> Vec<usize> {
        let mut holders: HashMap<Key, usize> = HashMap::new();
        let keys: Vec<HashSet<Key>> = self.docs.iter().map(|d| d.passages.iter().map(|p| p.key).collect()).collect();
        for k in keys.iter().flatten() {
            *holders.entry(*k).or_default() += 1;
        }
        let mut out = Vec::new();
        for (i, set) in keys.iter().enumerate().take(self.latest()) {
            if set.iter().all(|k| holders[k] > 1) {
                for k in set {
                    if let Some(n) = holders.get_mut(k) {
                        *n -= 1;
                    }
                }
                out.push(i);
            }
        }
        out
    }

    /// Vérifie que le disque correspond à l'analyse, et que rien ne se perd sauf accord explicite.
    pub fn check(&self, remove: &[usize], accept_loss: bool) -> Result<(), PruneError> {
        for d in &self.docs {
            if Stamp::of(&d.path).ok() != Some(d.stamp) {
                return Err(PruneError::Changed(d.name()));
            }
        }
        let kept: HashSet<Key> = (0..self.docs.len())
            .filter(|i| !remove.contains(i))
            .flat_map(|i| self.docs[i].passages.iter().map(|p| p.key))
            .collect();
        let lossless = remove.iter().all(|&i| self.docs[i].passages.iter().all(|p| kept.contains(&p.key)));
        if lossless || accept_loss { Ok(()) } else { Err(PruneError::WouldLose) }
    }

    /// Met des copies à la corbeille après contrôle. Renvoie les chemins réellement déplacés.
    pub fn discard(
        &self,
        remove: &[usize],
        accept_loss: bool,
        mut send: impl FnMut(&PathBuf) -> Result<(), String>,
    ) -> (Vec<PathBuf>, Option<PruneError>) {
        if let Err(e) = self.check(remove, accept_loss) {
            return (Vec::new(), Some(e));
        }
        let mut gone = Vec::new();
        for &i in remove {
            let path = &self.docs[i].path;
            if let Err(e) = send(path) {
                return (gone, Some(PruneError::Trash(self.docs[i].name(), e)));
            }
            gone.push(path.clone());
        }
        (gone, None)
    }

    /// Reconstruit la famille sans les fichiers donnés ; `None` s'il n'en reste qu'un.
    pub fn without(self, gone: &[PathBuf]) -> Option<Self> {
        let docs: Vec<Doc> = self.docs.into_iter().filter(|d| !gone.contains(&d.path)).collect();
        (docs.len() > 1).then(|| Self::new(docs))
    }

    /// Texte absent de la copie la plus récente, prêt à être enregistré.
    pub fn harvest(&self) -> Option<String> {
        let latest = self.latest();
        let mut seen = HashSet::new();
        let mut out = String::new();
        for i in (0..latest).rev() {
            let lines: Vec<&str> = self
                .missing(i, &[latest])
                .into_iter()
                .filter(|l| l.near.is_none())
                .map(|l| &self.docs[i].passages[l.passage])
                .filter(|p| seen.insert(p.key))
                .map(|p| p.text.as_str())
                .collect();
            if !lines.is_empty() {
                out.push_str(&format!("\r\n\r\nDans « {} »\r\n\r\n{}", self.docs[i].name(), lines.join("\r\n")));
            }
        }
        (!out.is_empty()).then(|| {
            format!("Passages absents de « {} », la copie la plus récente.{out}\r\n", self.docs[latest].name())
        })
    }
}

/// Forme les familles d'au moins deux copies, les plus fournies d'abord.
pub fn group(docs: Vec<Doc>) -> Vec<Family> {
    let sets: Vec<HashSet<u64>> = docs.par_iter().map(|d| shingles(&d.passages)).collect();
    let mut root: Vec<usize> = (0..docs.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }

    // Copies identiques : aucune limite de diffusion ne doit les séparer.
    let mut same: HashMap<Vec<Key>, usize> = HashMap::new();
    for (i, d) in docs.iter().enumerate() {
        let mut keys: Vec<Key> = d.passages.iter().map(|p| p.key).collect();
        keys.sort_unstable();
        keys.dedup();
        let first = *same.entry(keys).or_insert(i);
        root[i] = first;
    }

    let mut index: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, set) in sets.iter().enumerate().filter(|(i, _)| root[*i] == *i) {
        for s in set {
            index.entry(*s).or_default().push(i);
        }
    }
    // Les formules trop répandues ne comptent ni d'un côté ni de l'autre.
    let mut weight = vec![0u32; docs.len()];
    let mut shared: HashMap<(usize, usize), u32> = HashMap::new();
    for holders in index.values().filter(|h| h.len() <= MAX_SPREAD) {
        for (n, &a) in holders.iter().enumerate() {
            weight[a] += 1;
            for &b in &holders[n + 1..] {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    for ((a, b), n) in shared {
        let smallest = weight[a].min(weight[b]).max(1);
        if n >= 8 && n as f32 / smallest as f32 >= SAME_FAMILY {
            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
            root[ra.max(rb)] = ra.min(rb);
        }
    }

    let mut groups: HashMap<usize, Vec<Doc>> = HashMap::new();
    for (i, d) in docs.into_iter().enumerate() {
        groups.entry(find(&mut root, i)).or_default().push(d);
    }
    let mut out: Vec<Family> = groups.into_values().filter(|g| g.len() > 1).map(Family::new).collect();
    out.sort_by(|a, b| b.docs.len().cmp(&a.docs.len()).then_with(|| a.name.cmp(&b.name)));
    out
}

pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

fn shingles(passages: &[Passage]) -> HashSet<u64> {
    let all: Vec<String> = passages.iter().filter(|p| p.kind == Kind::Text).flat_map(|p| words(&p.text)).collect();
    all.windows(3)
        .map(|w| {
            let mut h = DefaultHasher::new();
            w.hash(&mut h);
            h.finish()
        })
        .collect()
}

fn jaccard(a: &HashSet<u64>, b: &HashSet<u64>) -> f32 {
    let common = a.intersection(b).count();
    common as f32 / (a.len() + b.len() - common).max(1) as f32
}

/// Ressemblance de deux phrases, de 0 à 1, selon leurs mots communs.
fn dice(a: &[String], b: &[String]) -> f32 {
    let total = a.len() + b.len();
    if a.len() < 4 || 2 * a.len().min(b.len()) < (REWORDED * total as f32) as usize {
        return 0.0;
    }
    let mut rest: Vec<&String> = b.iter().collect();
    let common = a.iter().filter(|w| rest.iter().position(|r| r == w).map(|i| rest.swap_remove(i)).is_some()).count();
    2.0 * common as f32 / total as f32
}

/// Nom de famille : le nom du fichier sans ses marques de version.
fn clean_name(path: &std::path::Path) -> String {
    const MARKS: &[&str] = &[
        "final",
        "finale",
        "def",
        "définitif",
        "definitif",
        "définitive",
        "copie",
        "copy",
        "corrigé",
        "corrige",
        "corrigée",
        "relu",
        "relue",
        "ok",
        "bis",
        "vf",
        "version",
        "new",
        "nouveau",
        "ancien",
        "old",
        "brouillon",
        "draft",
        "modif",
        "modifié",
        "vraiment",
    ];
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let parts: Vec<&str> =
        stem.split(|c: char| c.is_whitespace() || "_-()[].".contains(c)).filter(|w| !w.is_empty()).collect();
    let is_mark = |w: &str| {
        let w = w.to_lowercase();
        MARKS.contains(&w.as_str()) || (w.trim_start_matches('v').chars().all(|c| c.is_ascii_digit()) && w.len() < 4)
    };
    let mut kept: Vec<&str> = parts.iter().copied().filter(|w| !is_mark(w)).collect();
    if kept.is_empty() {
        kept = parts;
    }
    let name = kept.join(" ");
    let mut c = name.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or(stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nettoie_les_noms() {
        let n = |s: &str| clean_name(std::path::Path::new(s));
        assert_eq!(n("rapport_annuel_v2_FINAL (1).docx"), "Rapport annuel");
        assert_eq!(n("final.docx"), "Final");
        assert_eq!(n("budget 2026.xlsx"), "Budget 2026");
    }

    #[test]
    fn reconnait_une_reformulation() {
        let a = words("Le budget prévu est de 1200 euros par an");
        let b = words("Le budget prévu est de 1500 euros par an");
        assert!(dice(&a, &b) >= REWORDED);
        assert!(dice(&a, &words("La salle ouvre à huit heures précises")) < REWORDED);
    }
}
