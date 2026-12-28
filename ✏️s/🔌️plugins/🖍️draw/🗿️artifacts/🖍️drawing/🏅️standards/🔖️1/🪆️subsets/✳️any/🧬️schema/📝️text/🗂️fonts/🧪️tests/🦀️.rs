//! 🗂️ The font list, its search, stand-ins and the stepped intake follow the shared cases.
use super::*;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn carried(law: &serde_json::Value) -> Vec<CarriedFace<'_>> {
    law["carried"].as_array().unwrap().iter().map(|face| (face[0].as_str().unwrap(), face[1].as_str().unwrap(), face[2].as_u64().unwrap() as u16, face[3].as_bool().unwrap())).collect()
}

#[test]
fn the_font_list_and_its_search_follow_the_shared_cases() {
    let law = law();
    let bundled = law["bundled"].as_array().unwrap().iter().map(|face| (face[0].as_str().unwrap(), face[1].as_str().unwrap(), face[2].as_bool().unwrap())).collect::<Vec<_>>();
    let named = law["named"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
    for row in law["lists"].as_array().unwrap() {
        let entries = font_entries(&bundled, &carried(&law), &named, row["query"].as_str().unwrap());
        let actual = entries.iter().map(|entry| serde_json::json!([entry.family, entry.missing, entry.weights, entry.italic])).collect::<Vec<_>>();
        assert_eq!(&actual, row["rows"].as_array().unwrap());
    }
}

#[test]
fn a_missing_font_is_named_and_nothing_is_replaced() {
    let law = law();
    for row in law["resolutions"].as_array().unwrap() {
        let font = row["family"].as_str().map(|family| DrawingTextFont { family: family.into() });
        let resolved = resolve_text_font(font.as_ref(), row["weight"].as_u64().unwrap() as u16, row["italic"].as_bool().unwrap(), "Anta", &carried(&law));
        assert_eq!(resolved.asset.as_deref(), row["asset"].as_str(), "{row}");
        assert_eq!(resolved.notice.map(|notice| notice.en.contains("is missing")), row["notice"].as_str().map(|kind| kind == "missing"), "{row}");
    }
}

#[test]
fn a_font_file_enters_chunk_by_chunk_under_one_reference() {
    let framework = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find_map(|folder| Some(folder.join("🧰️framework")).filter(|found| found.is_dir())).unwrap();
    let bytes = std::fs::read(framework.join(law()["intake"].as_str().unwrap())).unwrap();
    let mut intake = FontIntake::new(&bytes, &[], 0).unwrap();
    let mut stored = Vec::new();
    while let Some((_, range)) = intake.step(&bytes).unwrap() { stored.push(range.len()); }
    let (asset, root) = intake.finish().unwrap();
    assert_eq!(stored.iter().sum::<usize>(), bytes.len());
    assert_eq!(asset.reference().unwrap().chunks(&root).unwrap().iter().map(|chunk| chunk.bytes).collect::<Vec<_>>(), stored);
    assert_eq!(asset.family.to_string_owner(), "Libertinus Serif");
}
