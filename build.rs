//! Ajoute l'icône et les informations de version à l'exécutable Windows.
fn main() {
    println!("cargo:rerun-if-changed=assets/bouture.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/bouture.ico")
        .set("ProductName", "Bouture")
        .set("FileDescription", "Bouture")
        .set_language(0x040C);
    if let Err(e) = res.compile() {
        panic!("ressources Windows : {e}");
    }
}
