//! 🫙️ Native shipped roots: the table states the declared on-demand file, and its tree is served blob by blob.
use super::*;

#[test]
fn the_shipped_table_states_the_declared_font_and_serves_its_tree() {
    let declared: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🔨️modules/◻️2d/📝️text/🔤️font/📇️catalog/⏬️on-demand/🔣️.json")).unwrap();
    for (entry, font) in SHIPPED_ROOTS.iter().zip(declared["fonts"].as_array().unwrap()) {
        assert_eq!((entry.root, entry.byte_size, entry.file), (font["root"].as_str().unwrap(), font["byteSize"].as_u64().unwrap(), font["file"].as_str().unwrap()));
    }
    let anchors = [PathBuf::from(env!("CARGO_MANIFEST_DIR"))];
    let root = shipped_blob(SHIPPED_ROOTS[0].root, &anchors).expect("the repository ships the font");
    assert_eq!(root.len(), 251 * 32);
    let first = root[..32].iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(shipped_blob(&first, &anchors).map(|chunk| chunk.len()), Some(65_536));
    assert_eq!(shipped_blob(&"0".repeat(64), &anchors), None);
}
