use semio_s_artifact_bim_model_bim::editor::bim::fixture::room;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::fillet::{filleted, OPENING};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, OpeningKind, Phase, Point2};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Beam, ModelSnapshot, Opening};

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn point(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")]
}

fn line(ends: &serde_json::Value) -> Axis {
    let [start, end] = [point(&ends[0]), point(&ends[1])];
    Axis::Line { start: Point2 { x: start[0], y: start[1] }, end: Point2 { x: end[0], y: end[1] } }
}

fn model(case: &serde_json::Value, walls: bool) -> ModelSnapshot {
    let mut model = room();
    let template = model.walls.values().next().cloned().expect("a wall");
    let beam_type = model.beam_types.keys().next().cloned().expect("a beam type");
    model.walls.cold_clear();
    for (index, id) in ["a", "b"].iter().enumerate() {
        let axis = line(&case["members"][index]);
        if walls {
            let mut wall = template.clone();
            wall.axis = axis;
            model.walls.cold_insert((*id).into(), wall);
        } else {
            model.beams.cold_insert((*id).into(), Beam { storey: template.storey.clone(), beam_type: beam_type.clone(), axis, top_offset: 0.0, end_top_offset: None, phase: Phase::New, name: String::new() });
        }
    }
    model
}

fn assert_line(axis: &Axis, ends: &serde_json::Value, case: &serde_json::Value) {
    let (Axis::Line { start, end } | Axis::Arc { start, end, .. }) = axis;
    let found = [start.x, start.y, end.x, end.y];
    let [a, b] = [point(&ends[0]), point(&ends[1])];
    for (got, want) in found.iter().zip([a[0], a[1], b[0], b[1]]) {
        assert!((got - want).abs() < 1e-8, "{found:?} in {case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn two_walls_and_two_beams_are_rounded_as_the_fixture_says() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("the fixture is JSON");
    for case in fixture["fillets"].as_array().expect("cases") {
        for walls in [true, false] {
            let model = model(case, walls);
            let radius = case["radius"].as_f64().expect("radius");
            let found = filleted(&model, ("a", point(&case["press"][0])), ("b", point(&case["press"][1])), radius, "arc", "Arc");
            if let Some(code) = case["code"].as_str() {
                let refusal = found.expect_err("refused");
                assert_eq!(refusal.0, code, "{case}");
                if let Some(largest) = case["largest"].as_f64() {
                    assert!((refusal.1.expect("the radius that fits") - largest).abs() < 1e-8, "{case}");
                }
                continue;
            }
            let after = found.expect("a fillet").iter().fold(model, |model, mutation| apply_model_mutation(&model, mutation).expect("the fillet applies"));
            let axis = |id: &str| if walls { after.walls[id].axis.clone() } else { after.beams[id].axis.clone() };
            assert_line(&axis("a"), &case["after"][0], case);
            assert_line(&axis("b"), &case["after"][1], case);
            let arc = axis("arc");
            assert_line(&arc, &serde_json::json!([case["arc"]["start"], case["arc"]["end"]]), case);
            let Axis::Arc { bulge, .. } = arc else { panic!("an arc") };
            assert!((bulge - case["arc"]["bulge"].as_f64().expect("bulge")).abs() < 1e-8, "{case}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_opening_left_outside_the_shortened_wall_refuses_the_fillet() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("the fixture is JSON");
    let case = &fixture["fillets"][0];
    let mut model = model(case, true);
    model.openings.cold_insert("hole".into(), Opening { host: "a".into(), kind: OpeningKind::Void { width: 0.8, height: 1.0 }, offset: 3.5, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: String::new() });
    let found = filleted(&model, ("a", point(&case["press"][0])), ("b", point(&case["press"][1])), 1.0, "arc", "Arc");
    assert_eq!(found.err(), Some((OPENING, None)));
}
