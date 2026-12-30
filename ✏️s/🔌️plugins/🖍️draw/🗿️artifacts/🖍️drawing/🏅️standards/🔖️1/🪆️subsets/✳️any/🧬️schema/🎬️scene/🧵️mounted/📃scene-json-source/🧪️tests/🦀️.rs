use super::*;

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure};
use semio_plugin::{app::original_lifecycle_effect_step, PluginLifecycleStep};
use super::super::candidate_json::CandidateJson;
use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_s_artifact_draw_drawing_model::{DrawingSceneGroup, PathSegment};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use serde_json::{json, Value};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 32768,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 4096,
    }
}

#[test]
fn viewer_projection_preserves_frame_groups_and_vector_path() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let node = &fixture["node"];
    let coordinates = |value: &Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let frame = coordinates(&fixture["frame"]);
    let frame = SceneFrame::new(frame[0], frame[1]);
    let plan = DocumentScenePlan {
        assets: Vec::new(),
        nodes: vec![DocumentSceneNode {
            source_path: vec![0],
            locked_ancestors: 0,
            id: node["id"].as_str().unwrap().into(),
            groups: vec![DrawingSceneGroup {
                id: node["group"].as_str().unwrap().into(),
                opacity: node["groupOpacity"].as_f64().unwrap(),
                blend_mode: "normal".into(),
                effect: None,
            }],
            transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            opacity: node["opacity"].as_f64().unwrap(),
            blend_mode: "normal".into(),
            visible: true,
            content: DocumentSceneContent::Path {
                segments: vec![
                    PathSegment::Move { to: coordinates(&node["segments"][0]) },
                    PathSegment::Line { to: coordinates(&node["segments"][1]) },
                ],
                fill_rule: FillRule::Nonzero,
                fill: None,
                stroke: None,
            },
        }],
    };
    let identity = SceneIdentity { instance: 1, base: 2, generation: 3, revision: [4; 32] };
    let mut candidate = CandidateJson::new(identity, 9, (&plan).into(), false, Some(frame), 1);
    let stock = RetainedCloneGrant {
        maximum_items: 1 << 20,
        maximum_copy_bytes: 1 << 24,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 24,
        maximum_depth: 4096,
    };
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(734), Generation(1), stock, || Some(1), u64::MAX, 1_000_000,
    );
    caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() }, |cx| {
        candidate.advance(identity, 9, (&plan).into(), &[], cx)
    }).unwrap();
    assert!(!candidate.ready());
    for _ in 0..10_000 {
        if candidate.ready() {
            break;
        }
        caller.turn(grant(), |cx| candidate.advance(identity, 9, (&plan).into(), &[], cx)).unwrap();
    }
    assert!(candidate.ready());
    let mut lane = None;
    caller.turn(grant(), |cx| {
        let (output, progress) = candidate.take(identity, 9, (&plan).into(), cx.retained_grant()).unwrap();
        lane = Some(output);
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(())
    }).unwrap();
    let lane = lane.unwrap();
    let wire: Vec<_> = (0..lane.len()).map(|index| *lane.retained_bytes().get(index).unwrap()).collect();
    let actual = serde_json::from_slice(&wire).unwrap();
    assert_eq!(normalize_numbers(actual), normalize_numbers(fixture["expected"].clone()));

    candidate.cancel();
    for _ in 0..1_000 {
        if candidate.terminal_is_empty() {
            break;
        }
        caller.turn(grant(), |cx| {
            let demand = candidate.close_demand(4096)?;
            let loan = cx.retained_grant();
            original_lifecycle_effect_step(cx, loan, demand, |_, effect| {
                let step = candidate.close_step(4096, effect)?;
                let done = candidate.terminal_is_empty();
                Ok((PluginLifecycleStep::retained(step, done), done))
            }).map_err(OriginalTurnFailure::from)?;
            Ok(())
        }).unwrap();
    }
    assert!(candidate.terminal_is_empty());
    let mut close = ControlledRetirement::retain(lane);
    for _ in 0..1_000 {
        if close.terminal_is_empty() {
            break;
        }
        caller.turn(grant(), |cx| {
            let demand = close.next_demand(4096)?;
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| close.step(4096, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(close.terminal_is_empty());
    caller.retire(grant());
}

fn normalize_numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64().unwrap()),
        Value::Array(values) => Value::Array(values.into_iter().map(normalize_numbers).collect()),
        Value::Object(entries) => Value::Object(entries.into_iter().map(|(key, value)| {
            (key, normalize_numbers(value))
        }).collect()),
        value => value,
    }
}

#[test]
fn viewer_images_share_asset_id_without_repeating_uri() {
    let fixture: Value = serde_json::from_str(include_str!("image-references.json")).unwrap();
    let asset = fixture["assetId"].as_str().unwrap();
    let SceneJsonValue::Object(keys) = image_field(asset, 1.0, 1.0, None, &[]).unwrap() else { panic!("expected image object") };
    assert_eq!(keys, &["assetId", "width", "height"]);
    for image in fixture["images"].as_array().unwrap() {
        let width = image["width"].as_f64().unwrap();
        let height = image["height"].as_f64().unwrap();
        let SceneJsonValue::Node(JsonWriteNode::String(id)) = image_field(asset, width, height, None, &[0]).unwrap() else { panic!("expected asset ID") };
        assert_eq!(id, image["assetId"].as_str().unwrap());
        assert_ne!(id, fixture["uri"].as_str().unwrap());
        assert!(matches!(image_field(asset, width, height, None, &[1]).unwrap(), SceneJsonValue::Node(JsonWriteNode::Number(Number::Float(value))) if value == width));
        assert!(matches!(image_field(asset, width, height, None, &[2]).unwrap(), SceneJsonValue::Node(JsonWriteNode::Number(Number::Float(value))) if value == height));
    }
}
