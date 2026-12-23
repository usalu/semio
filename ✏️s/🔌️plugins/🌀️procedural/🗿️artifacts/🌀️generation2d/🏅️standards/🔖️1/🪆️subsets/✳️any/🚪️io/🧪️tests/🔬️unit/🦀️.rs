use super::*;
use crate::export::serializers::artifacts::svg::v1_1::any::svg_of_scenes;
use crate::export::serializers::artifacts::txt::v_utf_8::any as txt_out;
use crate::import::deserializers::artifacts::txt::v_utf_8::any as txt_in;
use {semio_s_artifact_stdio_semio_drawing_export::encode_drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

const SCENE: &str = r#"{"width":100,"height":100,"nodes":[
  {"transform":[2,0,0,2,10,20],"node":{"kind":"rect","x":0,"y":0,"width":10,"height":10},"fill":{"kind":"solid","color":[1,0,0,1]},"opacity":1},
  {"transform":[1,0,0,1,0,0],"node":{"kind":"path","segments":[{"kind":"move","to":[0,0]},{"kind":"cubic","ctrl1":[5,-5],"ctrl2":[15,5],"to":[20,0]}]},"stroke":{"color":[0,0,1,1],"width":2,"cap":"butt","join":"miter","dash":[]},"opacity":0.5},
  {"transform":[1,0,0,1,0,0],"node":{"kind":"circle","cx":30,"cy":30,"r":5},"fill":{"kind":"solid","color":[0,1,0,1]},"opacity":1},
  {"transform":[1,0,0,1,0,0],"node":{"kind":"text","x":0,"y":45,"family":"Anta","content":"hi","size":12},"opacity":1}
]}"#;

#[test]
fn scene_nodes_become_a_drawing_with_their_transforms_applied() {
    let drawing = semio_drawing_from_scenes(&[SCENE.to_string()]).expect("drawing");
    assert_eq!(drawing.styles.len(), 4);
    assert_eq!(drawing.styles[1].stroke.map(|c| c.a), Some(0.5));
    let svg = String::from_utf8(encode_drawing(&drawing, SemioDrawingFormat::Svg).expect("svg")).expect("utf-8");
    assert!(svg.contains(">hi<"), "{svg}");
    let dxf = String::from_utf8(encode_drawing(&drawing, SemioDrawingFormat::Dxf).expect("dxf")).expect("dxf text");
    assert_eq!(dxf.matches("CIRCLE").count(), 1, "the circle stays a circle");
    let curve_dip = 15.0 * (0.5 - 3.0f64.sqrt() / 6.0) * (0.5 + 3.0f64.sqrt() / 6.0) * (3.0f64.sqrt() / 3.0);
    assert_eq!(drawing.canvas.width, 35.0 + 32.0);
    assert!((drawing.canvas.height - (47.4 + curve_dip + 32.0)).abs() < 0.05, "{}", drawing.canvas.height);
}

#[test]
fn svg_pages_keep_every_style_and_match_the_reviewed_files() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🖼️svg-page/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("svg page fixture");
    let scene = |value: &semio_framework_pack_json::Value| semio_framework_pack_json::to_string(value);
    for case in fixture.get("pages").and_then(|pages| pages.as_array()).expect("pages") {
        let scenes: Vec<String> = case.get("scenes").and_then(|scenes| scenes.as_array()).expect("scenes").iter().map(scene).collect();
        assert_eq!(svg_of_scenes(&scenes).expect("svg"), case.get("svg").and_then(|svg| svg.as_str()).expect("svg text"));
    }
    for refused in fixture.get("refused").and_then(|refused| refused.as_array()).expect("refused scenes") {
        assert!(svg_of_scenes(&[scene(refused)]).is_err(), "{refused:?}");
    }
    for case in fixture.get("carriedByTheStdioDrawing").and_then(|cases| cases.as_array()).expect("carried scenes") {
        let drawing = semio_drawing_from_scenes(&[scene(case.get("scene").expect("scene"))]).expect("carried");
        let paint = drawing.styles[0].paint.as_ref().expect("paint");
        let carried = match case.get("paint").and_then(|paint| paint.as_str()).expect("paint name") {
            "clip" => !paint.clip.is_empty(),
            "gradient" => paint.gradient.is_some(),
            "cap" => paint.cap.is_some(),
            "dash" => !paint.dash.is_empty(),
            _ => paint.miter_limit.is_some(),
        };
        assert!(carried, "{case:?}");
    }
}

#[test]
fn every_offered_format_writes_the_carried_scenes_and_reports_what_it_adjusts() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🖼️svg-page/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("svg page fixture");
    for list in ["carriedByTheStdioDrawing", "adjusted"] {
        for case in fixture.get(list).and_then(|cases| cases.as_array()).expect("cases") {
            let scene = semio_framework_pack_json::to_string(case.get("scene").expect("scene"));
            let expected: Vec<&str> = case.get("notices").and_then(|notices| notices.as_array()).expect("notices").iter().map(|code| code.as_str().expect("code")).collect();
            let kept: Vec<&str> = case.get("keptBy").and_then(|kept| kept.as_array()).into_iter().flatten().filter_map(|id| id.as_str()).collect();
            for format in crate::export::formats::EXPORT_FORMATS.iter().filter(|format| matches!(format.source, crate::export::formats::ExportSource::Drawing(_))) {
                let file = format.write_scenes(std::slice::from_ref(&scene)).expect(format.id);
                assert!(!file.value.data.is_empty(), "{}", format.id);
                for code in expected.iter().filter(|_| !kept.contains(&format.id)) {
                    assert!(file.notices.iter().any(|notice| notice.code.0 == *code), "{} {code} {:?}", format.id, file.notices);
                }
            }
        }
    }
}

#[test]
fn an_evaluation_without_geometry_is_refused() {
    assert!(semio_drawing_from_scenes(&[]).is_err());
    assert!(semio_drawing_from_scenes(&[r#"{"error":"unknown handle"}"#.to_string()]).is_err());
}

#[test]
fn txt_is_the_exact_dsl_carrier() {
    let document = semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot();
    let bytes = txt_out::serialize_bytes(&document).expect("txt export");
    let back = txt_in::deserialize_bytes(&bytes).expect("txt import");
    assert_eq!(<semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&back), <semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&document));
    back.retire_cold();
    document.retire_cold();
}

/// 🧱️ Builder transitions keep and retire the Demo snapshot and its inhabited dictionaries.
#[test]
fn builder_retires_demo_snapshot() {
    use semio_plugin::ArtifactBuilder;
    use semio_s_artifact_procedural_2d_mutations::change_slider_value;
    let builder = Generation2dBuilder::from_snapshot(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot());
    let (builder, outcome) = builder.mutate(change_slider_value("slider", 31.0));
    let (diff, _) = outcome.into_parts();
    diff.retire_cold();
    let snapshot = builder.build().expect("build committed Demo");
    let slider = snapshot.host_snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget) == "slider").expect("Demo slider");
    let json = semio_framework_pack_json::to_json_string(slider);
    assert!(json.contains("31"), "{json}");
    snapshot.retire_cold();
    let builder = Generation2dBuilder::from_snapshot(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot());
    let builder = builder.absorb(Default::default()).expect("empty diff applies");
    drop(builder);
    use semio_s_artifact_procedural_2d_model::diff::{Generation2dDiff, Generation2dWidgetsDelta, Generation2dWidgetRemoval};
    let invalid = Generation2dDiff { widgets: Some(Generation2dWidgetsDelta { removed: vec![Generation2dWidgetRemoval { id: "missing".into(), index: 0 }], ..Default::default() }), ..Default::default() };
    let builder = Generation2dBuilder::from_snapshot(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot());
    assert!(builder.absorb(invalid).is_err());
    drop(Generation2dBuilder::from_snapshot(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot()));
}

/// 🧾️ Multiple Demo inputs replace the analyzer snapshot through its retirement owner.
#[test]
fn analyzer_retires_previous_demo_source() {
    use pack::snapshot::ArtifactDsl;
    use semio_plugin::{ArtifactAnalyzer, io::AnalyzeSource};
    let source = semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot();
    let text = source.print_dsl();
    source.retire_cold();
    let analysis = Generation2dAnalyzer::analyze(&[AnalyzeSource::Text(&text), AnalyzeSource::Text(&text)]);
    let snapshot = analysis.parts.snapshot.expect("Demo analysis");
    assert!(!snapshot.host_snapshot.widgets.is_empty());
    snapshot.retire_cold();
}
