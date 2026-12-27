fn main() {
    println!("cargo:rerun-if-changed=../../assets/velltick.ico");
    println!("cargo:rerun-if-changed=app.rc");
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
