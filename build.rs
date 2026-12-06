fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::path::Path::new("assets/tile.ico").exists() {
        embed_resource::compile("assets/tile.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embedding assets/tile.ico failed (needs windres or rc.exe)");
    }
}
