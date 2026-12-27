//! 🧪️ The preview outline follows the pickable drawing layers and the live graph selection.
use super::*;

#[test]
fn outline_pages_keep_graph_selection_and_report_neighbours() {
    let fixture = semio_framework_pack_json::parse(include_str!("📄️paging.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let total = fixture.get("total").unwrap().as_f64().unwrap() as usize;
    let limit = fixture.get("limit").unwrap().as_f64().unwrap() as usize;
    let names = (0..total).map(|i| (format!("node{i}"), format!("Node {i}"))).collect::<Vec<_>>();
    let layers = names.iter().map(|(id, _)| Value::Object([("pickId".into(), flow_graph_node_target_id(id).into())].into_iter().collect())).collect::<Vec<_>>();
    for case in fixture.get("cases").unwrap().as_array().unwrap() {
        let strings = |key| case.get(key).unwrap().as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let selection = strings("selection");
        let paged = case.get("page").and_then(|page| Some((page.get("anchor")?.as_str()?, page.get("offset")?.as_f64()? as u64)));
        let offset = case.get("offset").unwrap().as_f64().unwrap() as usize;
        let outline = preview_outline(&layers, &names, &selection, paged, semio_plugin::Locale::En).unwrap();
        assert_eq!(outline.get("total").and_then(Value::as_f64), Some(total as f64));
        assert_eq!(outline.get("offset").and_then(Value::as_f64), Some(offset as f64));
        let rows = outline.get("rows").unwrap().as_array().unwrap();
        assert_eq!(rows.len(), limit);
        for (index, row) in rows.iter().enumerate() {
            assert_eq!(row.get("selected").and_then(Value::as_bool), Some(selection.contains(&format!("node{}", offset + index))));
        }
        assert_eq!(rows[0].get("id").and_then(Value::as_str), Some(flow_graph_node_target_id(&format!("node{offset}")).as_str()));
        assert_eq!(outline.get("before").and_then(Value::as_str), offset.checked_sub(1).map(|i| flow_graph_node_target_id(&format!("node{i}"))).as_deref());
        assert_eq!(outline.get("after").and_then(Value::as_str), (offset + limit < total).then(|| flow_graph_node_target_id(&format!("node{}", offset + limit))).as_deref());
        assert_eq!(outline.get("summary").and_then(Value::as_str), Some(format!("{} selected", selection.len()).as_str()));
        let page = outline.get("page").unwrap();
        assert_eq!(page.get("action").and_then(Value::as_str), Some("setPreviewOutlinePage"));
        assert_eq!(page.get("step").and_then(Value::as_f64), fixture.get("step").and_then(Value::as_f64));
        let targets = names.iter().map(|(id, _)| flow_graph_node_target_id(id)).collect::<Vec<_>>();
        let world = preview_outline_targets(targets.iter().map(String::as_str), &names, &selection, paged, semio_plugin::Locale::En).unwrap();
        assert_eq!(world, outline);
    }
}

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
        let actual = preview_outline(layers, &names, &selection, None, locale).unwrap();
        assert_eq!(actual.get("rows"), fixture.get("rows"));
        let expected = fixture.get("expected").unwrap().get(key).unwrap();
        for field in ["label", "hint", "summary"] { assert_eq!(actual.get(field), expected.get(field)); }
        assert_eq!(actual.get("domainId").and_then(Value::as_str), Some(FLOW_INTERACTION_GRAPH));
        assert_eq!(actual.get("granularity").and_then(Value::as_str), Some(FLOW_PREVIEW_NODE_GRANULARITY));
        assert_eq!(actual.get("total").and_then(Value::as_f64), Some(2.0));
        let page = actual.get("page").unwrap();
        let (earlier, later) = if key == "en" { ("Earlier", "Later") } else { ("Zurück", "Weiter") };
        assert_eq!(page.get("earlier").and_then(Value::as_str), Some(earlier));
        assert_eq!(page.get("later").and_then(Value::as_str), Some(later));
        for empty in fixture.get("emptyLayers").unwrap().as_array().unwrap() {
            assert!(preview_outline(empty.as_array().unwrap(), &names, &selection, None, locale).is_none());
        }
    }
}

#[test]
fn world_outline_uses_emitted_geometry_and_drawing_targets() {
    let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let names = fixture.get("names").unwrap().as_array().unwrap().iter().map(|row| { let values = row.as_array().unwrap(); (values[0].as_str().unwrap().to_string(), values[1].as_str().unwrap().to_string()) }).collect::<Vec<_>>();
    let selected = vec!["beta".to_string()];
    let world = fixture.get("world").unwrap();
    let targets = world.get("targets").unwrap().as_array().unwrap().iter().map(|target| target.as_str().unwrap());
    let actual = preview_outline_targets(targets, &names, &selected, None, semio_plugin::Locale::En).unwrap();
    assert_eq!(actual.get("rows"), fixture.get("rows"));
    assert_eq!(actual.get("total").and_then(Value::as_f64), Some(2.0));
    assert_eq!(actual.get("summary").and_then(Value::as_str), Some("1 selected"));
    assert_eq!(actual.get("page").unwrap().get("action").and_then(Value::as_str), Some("setPreviewOutlinePage"));
    assert!(preview_outline_targets(std::iter::empty(), &names, &selected, None, semio_plugin::Locale::En).is_none());
}
