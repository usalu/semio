//! 🏗️ Compiles authored workspace admission policy.
#[path = "../../🏭️metadata/🦀️.rs"]
mod metadata;

fn main() {
    let package = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = package.ancestors().nth(8).expect("checkout root");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    metadata::write_namespace_metadata(root, &output);
}
