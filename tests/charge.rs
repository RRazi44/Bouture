//! Mesure sur un dossier réel : `BOUTURE_DOSSIER=… cargo test --release --test charge -- --ignored --nocapture`.
#![allow(clippy::unwrap_used)]
use bouture::engine::scan;

#[test]
#[ignore = "demande un dossier"]
fn duree() {
    let root = std::env::var("BOUTURE_DOSSIER").unwrap();
    let t = std::time::Instant::now();
    let r = scan::run(root.as_ref(), &scan::Progress::default()).unwrap();
    let sizes: Vec<_> = r.families.iter().map(|f| (f.name.clone(), f.docs.len())).collect();
    println!("{} lus, {} non lus, {sizes:?}, {:?}", r.read, r.unread.len(), t.elapsed());
}
