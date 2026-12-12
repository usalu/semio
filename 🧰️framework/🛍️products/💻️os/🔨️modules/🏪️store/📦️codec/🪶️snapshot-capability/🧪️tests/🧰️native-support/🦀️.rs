/// 📥️ Reads a committed language-agnostic fixture at run time, by its path relative to the calling test file (`file!()`), so the test closure stays inside the source gate instead of embedding the bytes.
/// @see <https://doc.rust-lang.org/std/macro.include_str.html>
pub fn fixture_json(source: &str, relative: &str) -> serde_json::Value {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.ancestors().find(|ancestor| ancestor.join(source).is_file()).unwrap_or_else(|| panic!("test file {source} below {}", manifest.display()));
    let path = root.join(source).parent().unwrap().join(relative);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()))
}

#[allow(dead_code)]
#[path = "../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs"]
pub mod original_close;
#[allow(dead_code)]
#[path = "../🫴️receiving/🦀️.rs"]
pub mod receiving;
