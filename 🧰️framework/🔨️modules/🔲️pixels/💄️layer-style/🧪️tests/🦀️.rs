//! 🧪️ Inspector edits of a layer style against the shared cases.
use super::*;
use serde_json::Value;

/// 🧾️ A fixture style, read member by member so the crate needs no codec for its own test.
fn style(value: &Value) -> Option<LayerStyle> {
    let number = |row: &Value, key: &str| row[key].as_f64().expect("number");
    let text = |row: &Value, key: &str| row[key].as_str().expect("text").to_string();
    (!value.is_null()).then(|| LayerStyle {
        drop_shadow: value.get("dropShadow").map(|row| LayerDropShadow { color: text(row, "color"), opacity: number(row, "opacity"), offset_x: number(row, "offsetX"), offset_y: number(row, "offsetY"), blur: number(row, "blur") }),
        outline: value.get("outline").map(|row| LayerOutline { color: text(row, "color"), width: number(row, "width"), position: LayerOutlinePosition::parse(row["position"].as_str().expect("position")).expect("known position") }),
    })
}

#[test]
fn shared_edits_produce_their_style_or_fault() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture parses");
    for row in fixture["edits"].as_array().expect("edits") {
        let current = style(&row["current"]);
        let result = LayerStyle::edited(current.as_ref(), row["field"].as_str().expect("field"), row["value"].as_str().expect("value"));
        match row.get("fault") {
            Some(code) => assert_eq!(result.map_err(LayerStyleFault::code).err(), code.as_str(), "{}", row["name"]),
            None => assert_eq!(result, Ok(style(&row["style"])), "{}", row["name"]),
        }
    }
}
