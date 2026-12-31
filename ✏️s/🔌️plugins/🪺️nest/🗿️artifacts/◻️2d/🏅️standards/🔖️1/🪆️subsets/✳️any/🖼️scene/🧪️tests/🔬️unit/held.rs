//! 🧪️ Private held projection law.

use super::paint::{layers, Marks};
use super::*;

fn document() -> Nest2dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn projection_excludes_hidden_pinned_and_held_previews() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/preview-held-projection.json")).unwrap();
    let mut document = document();
    document.stock[0].quantity = fixture["stockQuantity"].as_u64().unwrap() as u32;
    let row = |id: &str| document.placements.iter().find(|row| row.key().to_string() == id).unwrap().clone();
    let candidate = |mut row: Nest2dPlacement| { row.stock_copy = fixture["extraCopy"].as_u64().unwrap() as u32; row };
    let pinned = candidate(row(fixture["pinnedKey"].as_str().unwrap()));
    let base = project(&document, &[]);
    let copies = |projection: &Projection| serde_json::json!(projection.sheets.iter().map(|sheet| sheet.copy).collect::<Vec<_>>());
    let projected = project(&document, std::slice::from_ref(&pinned));
    assert_eq!(copies(&projected), fixture["expectedBaseCopies"]);
    assert_eq!(projected.fit.scale, base.fit.scale);
    let marks = Marks { preview: vec![pinned], ..Marks::default() };
    let layers: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    assert!(!layers.iter().any(|layer| layer["id"] == "stock:board:1"));
    let held = candidate(row(fixture["heldKey"].as_str().unwrap()));
    let key = held.key();
    let held_keys = [key].into();
    assert_eq!(copies(&project_with_held(&document, std::slice::from_ref(&held), &held_keys)), fixture["expectedBaseCopies"]);
    let mut waiting = held;
    waiting.copy = 2;
    assert_eq!(waiting.key().to_string(), fixture["waitingKey"].as_str().unwrap());
    let waiting_held = [waiting.key()].into();
    assert_eq!(copies(&project_with_held(&document, &[waiting], &waiting_held)), fixture["expectedVisibleCopies"]);
}

