//! 🎯️ Operands picked in the viewport reach the running tool at once (`🧫️fixtures/🎯️tool-picks`).
//! @see [`super::super`]

use super::*;
use semio_framework_test_fixtures::fixture_path;

fn ids(value: Option<&DslValue>) -> Vec<String> {
    value.and_then(DslValue::as_array).into_iter().flatten().filter_map(|entry| entry.as_str().or_else(|| entry.get("id").and_then(DslValue::as_str)).map(str::to_string)).collect()
}

#[semio_framework_async_macros::async_test]
async fn picked_operands_feed_the_tool_at_once() {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🎯️tool-picks/🔣️.json")).expect("shared fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"));
    for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        let mut session = start_session(case.get("interaction").and_then(DslValue::as_str).expect("interaction"), CadPaneId::Shape).expect("session");
        for event in ids(case.get("events")) {
            assert!(apply_event(&mut session, &event, None), "{name}: {event}");
        }
        assert!(!picks_operands(&session), "{name}: nothing picked yet");
        for click in case.get("clicks").and_then(DslValue::as_array).expect("clicks") {
            pick_for_tool(&mut session, &CommitScene::default(), click.get("id").and_then(DslValue::as_str).expect("id"), None);
            assert_eq!(Some(session.state.as_str()), click.get("state").and_then(DslValue::as_str), "{name}");
            let (accept, picked) = tool_pick(&session).map_or((None, Vec::new()), |(accept, picked)| (Some(accept), picked));
            assert_eq!(accept, click.get("accept").filter(|value| !value.is_null()).map(|value| ids(Some(value))), "{name}: accept");
            assert_eq!(picked, ids(click.get("picked")), "{name}: picked");
            for (field, held) in click.get("context").and_then(DslValue::as_object).expect("context") {
                assert_eq!(ids(session.context.0.get(field)), ids(Some(held)), "{name}: {field}");
            }
            assert!(picks_operands(&session), "{name}: the document selection no longer feeds the tool");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_picked_face_or_edge_of_a_solid_resolves() {
    let raw = std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/🎯️component-operands/🔣️.json")).expect("shared fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"));
    let numbers = |value: Option<&DslValue>| value.and_then(DslValue::as_array).into_iter().flatten().filter_map(DslValue::as_f64).collect::<Vec<_>>();
    let body = fixture.get("box").expect("box");
    let id = body.get("id").and_then(DslValue::as_str).expect("id");
    let triple = |key: &str| <[f64; 3]>::try_from(numbers(body.get(key))).expect("three numbers");
    let object = semio_s_artifact_cad_cad_model::geometry::CadObject { id: id.into(), label: CadObjectName::literal(id), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin: triple("origin"), orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: Some(triple("extent")), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
    let scene = CommitScene::new(vec![object], None);
    let sorted = |mut values: Vec<f64>| {
        values.sort_by(f64::total_cmp);
        values
    };
    let close = |got: Vec<f64>, want: Vec<f64>| {
        assert_eq!(got.len(), want.len(), "{got:?}");
        assert!(got.iter().zip(&want).all(|(got, want)| (got - want).abs() < 1e-4), "{got:?} is not {want:?}");
    };
    let areas = (0..6).map(|index| scene.component(&format!("{id}.face.{index}")).expect("face")).inspect(|face| assert!(face.flat())).map(|face| face.area()).collect();
    close(sorted(areas), numbers(fixture.get("faceAreas")));
    for index in 0..6 {
        let outline = scene.component(&format!("{id}.face.{index}")).and_then(|face| face.outline()).expect("outline");
        assert_eq!(outline.len(), 4, "a box face has four corners");
    }
    let lengths = (0..12).map(|index| scene.picked_edge_run(&format!("{id}.edge.{index}")).expect("edge").iter().map(CurvePiece::length).sum()).collect();
    close(sorted(lengths), numbers(fixture.get("edgeLengths")));
    for case in fixture.get("owners").and_then(DslValue::as_array).expect("owners") {
        let ids = |key: &str| case.get(key).and_then(DslValue::as_array).into_iter().flatten().filter_map(|value| value.as_str().map(str::to_string)).collect::<Vec<_>>();
        assert_eq!(scene.operand_objects(ids("ids")), ids("objects"));
    }
}
