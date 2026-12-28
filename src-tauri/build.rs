fn main() {
    // O compilador de recursos do Windows incorpora o ICO no executável.
    println!("cargo:rerun-if-changed=icons/icon.ico");
    tauri_build::build()
}
