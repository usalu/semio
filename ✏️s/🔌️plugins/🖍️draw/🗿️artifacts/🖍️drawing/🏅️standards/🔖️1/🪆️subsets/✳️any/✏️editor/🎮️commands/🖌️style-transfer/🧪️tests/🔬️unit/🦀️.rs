use super::{style_operations, DrawingMutation, DrawingStyle};
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_shape_layer_rect, identity::DrawingIdentity, layer_base_mut, snapshot::DrawingSnapshot, DrawingLayerNode};

fn layer(row: &serde_json::Value) -> DrawingLayerNode {
    let id = row["id"].as_str().unwrap();
    let identity = DrawingIdentity::admit(id.to_string().into()).expect("nonempty identity");
    let mut layer = match row["children"].as_array() {
        Some(children) => {
            let DrawingLayerNode::Group(mut group) = create_drawing_group_layer(identity, id) else { unreachable!() };
            group.children = children.iter().map(layer).collect::<Vec<_>>().into();
            DrawingLayerNode::Group(group)
        }
        None => create_drawing_shape_layer_rect(identity, id),
    };
    let base = layer_base_mut(&mut layer);
    base.id = id.into();
    base.locked = row["locked"].as_bool().unwrap();
    base.opacity = row["opacity"].as_f64().unwrap();
    base.blend_mode = row["blendMode"].as_str().unwrap().into();
    base.attributes.fill = row.get("fill").map(|fill| serde_json::from_value(fill.clone()).unwrap());
    base.attributes.stroke = row.get("stroke").map(|stroke| serde_json::from_value(stroke.clone()).unwrap());
    layer
}

#[test]
fn shared_style_transfer_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rows = fixture["layers"].as_array().unwrap();
    let document = DrawingSnapshot { layers: rows.iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() };
    for case in fixture["cases"].as_array().unwrap() {
        let source = layer(rows.iter().find(|row| row["id"] == case["from"]).unwrap());
        let style = if case["parts"] == "paint" { DrawingStyle::paint(&source) } else { DrawingStyle::of(&source) };
        let ids: Vec<String> = serde_json::from_value(case["selection"].clone()).unwrap();
        let operations = style_operations(&document, &ids, &style);
        match case["changes"].as_array() {
            None => assert!(operations.is_err(), "{}", case["name"]),
            Some(changes) => {
                let actual = operations.unwrap().iter().map(|edit| {
                    let (member, id) = match edit {
                        DrawingMutation::ReplaceLayerFill(edit) => ("fill", &edit.layer_id),
                        DrawingMutation::ReplaceLayerStroke(edit) => ("stroke", &edit.layer_id),
                        DrawingMutation::SetLayerOpacity(edit) => ("opacity", &edit.layer_id),
                        DrawingMutation::SetLayerBlendMode(edit) => ("blendMode", &edit.layer_id),
                        _ => panic!("unexpected style mutation"),
                    };
                    serde_json::Value::String(format!("{member}:{id}"))
                }).collect::<Vec<_>>();
                assert_eq!(&actual, changes, "{}", case["name"]);
            }
        }
    }
}

#[test]
fn copy_source_follows_selection_order_even_when_document_order_differs() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let document=DrawingSnapshot {layers:fixture["layers"].as_array().unwrap().iter().map(layer).collect(),..Default::default()};
    for case in fixture["copyCases"].as_array().unwrap() {
        let ids:Vec<String>=serde_json::from_value(case["selection"].clone()).unwrap();
        let found=crate::copy_style::style_source(&document,&ids).map(|layer|semio_s_artifact_draw_drawing_model::layer_base(layer).id.to_string_owner());
        assert_eq!(found.as_deref(),case["source"].as_str(),"{}",case["name"]);
        let history=semio_plugin::HistoryView::empty();let view=semio_plugin::ArtifactView::new(&document,&history);
        let config=semio_plugin::NoConfig {};let cfg=semio_plugin::ConfigView {snapshot:&config,window:None};
        let mut session=semio_s_artifact_draw_drawing_editor_tool::DrawingSession::default();session.interaction.ids=ids;
        let emitted=crate::copy_style::handle(&crate::copy_style::CopyStyle {},&view,&cfg,&mut session);
        if let Some(id)=case["source"].as_str() {
            assert!(emitted.unwrap().artifact_mutations.is_empty());
            let copied:DrawingStyle=semio_framework_pack_json::from_json_str(&session.window_transient.style_clipboard,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            assert_eq!(copied,DrawingStyle::of(semio_s_artifact_draw_drawing_model::find_drawing_layer(&document,id).unwrap()));
        }else {assert!(emitted.is_err());assert!(session.window_transient.style_clipboard.is_empty());}
    }
}
