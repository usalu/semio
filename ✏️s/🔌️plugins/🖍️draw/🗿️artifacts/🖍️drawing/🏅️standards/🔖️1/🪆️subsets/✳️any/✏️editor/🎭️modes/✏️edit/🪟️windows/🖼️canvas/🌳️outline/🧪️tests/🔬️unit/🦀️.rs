//! ♿️ The canvas outline names layers in the viewer's language and states their selection, lock and visibility.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn outline_rows_follow_the_locale() {
    let fixture = fixture();
    let mut document = DrawingSnapshot::default();
    for spec in fixture["layers"].as_array().unwrap() {
        let identity = DrawingIdentity::admit(spec["id"].as_str().unwrap().to_string().into()).expect("nonempty authored identity");
        let mut layer = semio_s_artifact_draw_drawing_model::create_layer_by_kind(identity, spec["kind"].as_str().unwrap());
        let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
        base.name = spec["name"].as_str().unwrap().into();
        base.locked = spec["locked"].as_bool().unwrap();
        base.visible = spec["visible"].as_bool().unwrap();
        document.layers.push(layer);
    }
    let selection = fixture["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for (locale, labels) in [("en", &DrawingPlayLabels::NATIVE_EN), ("de", &DrawingPlayLabels::NATIVE_DE)] {
        let outline: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&canvas_outline(&document, labels, "selectDirect", &selection, &[], &[], &[]))).unwrap();
        assert_eq!(outline["rows"], fixture["expected"][locale]["rows"], "{locale}");
        assert_eq!(outline["summary"], fixture["expected"][locale]["summary"], "{locale}");
        assert_eq!(outline["total"].as_f64(), Some(3.0));
    }
}

#[test]
fn the_window_keeps_the_anchor_in_view() {
    for row in fixture()["windows"].as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap() as usize;
        assert_eq!(outline_offset(number("total"), number("anchor"), row["paged"].as_u64().map(|paged| paged as usize)), number("offset"), "{row}");
    }
}

#[test]
fn every_drawing_tool_has_a_keyboard_cursor() {
    for utility in semio_s_artifact_draw_drawing_model::DRAWING_UTILITY_IDS {
        let acts_on_the_selection = utility.starts_with("select") || matches!(*utility, "editNodes" | "transformMove");
        assert_eq!(super::super::keyboard_cursor_mode(utility).is_none(), acts_on_the_selection, "{utility}");
    }
}
