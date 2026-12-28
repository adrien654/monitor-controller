//! Icône du fichier .exe.
fn main() {
    println!("cargo:rerun-if-changed=icone.ico");
    let icone = std::env::current_dir().unwrap().join("icone.ico").display().to_string().replace('\\', "/");
    let rc = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("appli.rc");
    std::fs::write(&rc, format!("1 ICON \"{icone}\"\n")).unwrap();
    embed_resource::compile(&rc, embed_resource::NONE).manifest_optional().unwrap();
}
