fn main() {
    if std::env::var("TARGET").as_deref() == Ok("wasm32-wasip2") {
        println!("cargo:rustc-link-arg-cdylib=--strip-all");
        println!("cargo:rustc-link-arg-cdylib=--keep-section=target_features");
        println!("cargo:rustc-link-arg-cdylib=--keep-section=producers");
    }
}
