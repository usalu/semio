use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base_mut, DrawingLayerNode, PathSegment};

fn identity(id: String) -> DrawingIdentity {
    DrawingIdentity::admit(id.into()).expect("nonempty authored identity")
}

fn path(id: String, segments: usize) -> DrawingLayerNode {
    let segments: Vec<PathSegment> = (0..segments).map(|at| PathSegment::Line { to: [at as f64, 0.0] }).collect();
    semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity(id), "Path", segments.into())
}

#[test]
fn excess_is_reported_at_the_shared_limits() {
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🚧️excess/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let count = |key: &str| row[key].as_u64().unwrap() as usize;
        let segments = count("segments");
        let mut layers: Vec<DrawingLayerNode> = (0..count("layers")).map(|at| path(format!("layer-{at}"), segments)).collect();
        if count("children") > 0 {
            let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity("Group".into()), "Group");
            layer_base_mut(&mut group).id = "group".into();
            let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
            (0..count("children")).for_each(|at| body.children.push(path(format!("child-{at}"), segments)));
            layers = vec![group];
        }
        let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
        let expected = row["excess"].as_str().map(|name| match name {
            "layers" => SceneExcess::Layers,
            "segments" => SceneExcess::Segments,
            _ => SceneExcess::Assets,
        });
        assert_eq!(visible_excess(&document, false, None), expected, "{}", row["name"]);
        assert_eq!(visible_excess(&document, false, Some(SceneExcess::Points)), expected.or(Some(SceneExcess::Points)));
        assert_eq!(visible_excess(&document, true, Some(SceneExcess::Points)), None);
        if let Some(excess) = expected {
            let [en, de] = excess.messages();
            assert!(en.contains("too large") && de.contains("zu groß"), "{}", row["name"]);
            let records: serde_json::Value = serde_json::from_str(&excess_scene(&de, [0.0, 0.0, 2.0]).layers_json).unwrap();
            assert_eq!(records[0]["text"]["content"], serde_json::Value::String(de), "{}", row["name"]);
        }
    }
}
