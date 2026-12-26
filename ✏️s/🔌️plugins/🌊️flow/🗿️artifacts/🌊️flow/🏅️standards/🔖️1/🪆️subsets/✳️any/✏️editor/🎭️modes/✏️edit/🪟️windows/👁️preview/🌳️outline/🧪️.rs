//! 🧪️ The preview outline follows the pickable drawing layers and the live graph selection.
use super::*;

#[test]
fn outline_uses_visible_pick_targets_and_localized_names() {
    let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let names = fixture.get("names").unwrap().as_array().unwrap().iter().map(|row| {
        let values = row.as_array().unwrap();
        (values[0].as_str().unwrap().to_string(), values[1].as_str().unwrap().to_string())
    }).collect::<Vec<_>>();
    let layers = fixture.get("layers").unwrap().as_array().unwrap();
    let selection = fixture.get("selection").unwrap().as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for (locale, key) in [(semio_plugin::Locale::En, "en"), (semio_plugin::Locale::De, "de")] {
        let actual = preview_outline(layers, &names, &selection, locale).unwrap();
        assert_eq!(actual.get("rows"), fixture.get("rows"));
        let expected = fixture.get("expected").unwrap().get(key).unwrap();
        for field in ["label", "hint", "summary"] { assert_eq!(actual.get(field), expected.get(field)); }
        assert_eq!(actual.get("domainId").and_then(Value::as_str), Some(FLOW_INTERACTION_GRAPH));
        assert_eq!(actual.get("granularity").and_then(Value::as_str), Some(FLOW_PREVIEW_NODE_GRANULARITY));
        assert_eq!(actual.get("total").and_then(Value::as_f64), Some(2.0));
        for empty in fixture.get("emptyLayers").unwrap().as_array().unwrap() {
            assert!(preview_outline(empty.as_array().unwrap(), &names, &selection, locale).is_none());
        }
    }
}

#[test]
fn world_outline_uses_emitted_geometry_and_drawing_targets() {
    let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let names = fixture.get("names").unwrap().as_array().unwrap().iter().map(|row| { let values = row.as_array().unwrap(); (values[0].as_str().unwrap().to_string(), values[1].as_str().unwrap().to_string()) }).collect::<Vec<_>>();
    let selected = vec!["beta".to_string()];
    let world = fixture.get("world").unwrap();
    let instances = semio_framework_pack_json::to_string(world.get("instances").unwrap());
    let planes = semio_framework_pack_json::to_string(world.get("planes").unwrap());
    let actual = world_preview_outline(&instances, Some(&planes), &names, &selected, semio_plugin::Locale::En).unwrap();
    assert_eq!(actual.get("rows"), fixture.get("rows"));
    assert_eq!(actual.get("total").and_then(Value::as_f64), Some(2.0));
    assert_eq!(actual.get("summary").and_then(Value::as_str), Some("1 selected"));
    assert_eq!(actual.get("page").unwrap().get("granularity").and_then(Value::as_str), Some(FLOW_PREVIEW_NODE_GRANULARITY));
    assert!(world_preview_outline("[]", None, &names, &selected, semio_plugin::Locale::En).is_none());
}
