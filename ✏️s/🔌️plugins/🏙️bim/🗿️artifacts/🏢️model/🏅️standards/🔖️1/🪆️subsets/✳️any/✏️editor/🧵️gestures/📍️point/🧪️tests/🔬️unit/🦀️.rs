use semio_s_artifact_bim_model_bim::editor::bim::fixture::{model, room, Rig};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Point2, SpaceBoundary, StairFlight, TopConstraint, Turn};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::GestureKey;
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::stair_runs::run_of;

#[semio_framework_async_macros::async_test]
async fn one_click_stands_a_column_of_the_first_type_on_the_storey() {
    let mut rig = Rig::plan("column", model());
    let step = rig.down(2.0, 3.0);
    let [ModelMutation::CreateColumn(create)] = step.mutations.as_slice() else { panic!("one create-column") };
    assert_eq!((create.column.position, create.column.column_type.as_str(), create.column.rotation), (Point2 { x: 2.0, y: 3.0 }, "col-30", 0.0));
    assert_eq!(create.column.top, TopConstraint::StoreyTop { offset: 0.0 });
    assert!(rig.snapshot.columns.len() == 1 && create.column.name == "Column 1");
}

#[semio_framework_async_macros::async_test]
async fn a_space_is_seeded_by_the_click_and_numbered_with_the_next_free_number() {
    let mut rig = Rig::plan("space", room());
    let step = rig.down(4.0, 3.0);
    let [ModelMutation::CreateSpace(first)] = step.mutations.as_slice() else { panic!("one create-space") };
    assert_eq!(first.space.boundary, SpaceBoundary::Bounded { seed: Point2 { x: 4.0, y: 3.0 } });
    assert_eq!(first.space.number, "1");
    let step = rig.down(5.0, 2.0);
    let [ModelMutation::CreateSpace(second)] = step.mutations.as_slice() else { panic!("one create-space") };
    assert_eq!(second.space.number, "2");
    rig.snapshot.spaces.values_mut().for_each(|space| space.number = "104".into());
    let step = rig.down(2.0, 2.0);
    let [ModelMutation::CreateSpace(third)] = step.mutations.as_slice() else { panic!("a create-space") };
    assert_eq!(third.space.number, "105", "the next number goes past the highest");
}

#[semio_framework_async_macros::async_test]
async fn a_stair_is_pressed_at_its_foot_and_dragged_in_its_direction() {
    let mut rig = Rig::plan("stair", model());
    assert!(rig.down(1.0, 1.0).mutations.is_empty());
    rig.mv(1.0, 4.0);
    let step = rig.up(1.0, 4.0);
    let [ModelMutation::CreateStair(create)] = step.mutations.as_slice() else { panic!("one create-stair") };
    assert_eq!(create.stair.start, Point2 { x: 1.0, y: 1.0 });
    assert!((create.stair.direction - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert_eq!((create.stair.flight.clone(), create.stair.top.clone(), create.stair.width), (StairFlight::Straight, TopConstraint::StoreyTop { offset: 0.0 }, 1.0));
}

#[semio_framework_async_macros::async_test]
async fn a_stair_can_also_be_clicked_foot_then_direction() {
    let mut rig = Rig::plan("stair", model());
    rig.click(0.0, 0.0);
    assert!(rig.snapshot.stairs.is_empty(), "a click without a drag only fixes the foot");
    let step = rig.click(3.0, 0.0);
    let [ModelMutation::CreateStair(create)] = step.mutations.as_slice() else { panic!("one create-stair") };
    assert!(create.stair.direction.abs() < 1e-9);
    rig.click(5.0, 5.0);
    rig.escape();
    assert!(rig.click(6.0, 5.0).mutations.is_empty(), "escape forgot the foot");
}

const TURNS: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn the_keys_draw_turned_flights_as_the_fixture_says() {
    let fixture: serde_json::Value = serde_json::from_str(TURNS).expect("the fixture is JSON");
    let point = |value: &serde_json::Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
    let close = |found: Point2, wanted: [f64; 2]| (found.x - wanted[0]).abs() < 1e-9 && (found.y - wanted[1]).abs() < 1e-9;
    for case in fixture["stairs"].as_array().expect("cases") {
        let mut snapshot = model();
        snapshot.storeys.values_mut().for_each(|storey| storey.height = fixture["storeyHeight"].as_f64().expect("height"));
        let mut rig = Rig::plan("stair", snapshot);
        for key in case["keys"].as_array().expect("keys") {
            let key = if key.as_str() == Some("next") { GestureKey::Next } else { GestureKey::Mirror };
            assert!(rig.key(key).0, "the stair tool takes its keys");
        }
        let ([x, y], [tx, ty]) = (point(&fixture["foot"]), point(&fixture["toward"]));
        rig.click(x, y);
        rig.mv(tx, ty);
        assert!(!rig.preview.marks.is_empty(), "the flights are previewed");
        let step = rig.click(tx, ty);
        let [ModelMutation::CreateStair(create)] = step.mutations.as_slice() else { panic!("one create-stair in {case}") };
        let expected = match case["shape"].as_str() {
            Some("l-turn") => StairFlight::LTurn { split: 0.5, turn: if case["turn"].as_str() == Some("left") { Turn::Left } else { Turn::Right } },
            Some("u-turn") => StairFlight::UTurn { gap: 0.1 },
            _ => StairFlight::Straight,
        };
        assert_eq!(create.stair.flight, expected, "{case}");
        let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &rig.snapshot, |inference| inference.clone());
        let level = inference.storey_levels.get(&create.stair.storey).expect("the storey level");
        let run = run_of(&create.stair, level, None);
        assert_eq!((run.flights.len(), run.landings.len()), (case["flights"].as_array().expect("flights").len(), case["landings"].as_array().expect("landings").len()), "{case}");
        for (flight, wanted) in run.flights.iter().zip(case["flights"].as_array().expect("flights")) {
            assert!(close(flight.start, point(&wanted["start"])) && (flight.direction - wanted["degrees"].as_f64().expect("degrees").to_radians()).abs() < 1e-9 && u64::from(flight.risers) == wanted["risers"].as_u64().expect("risers"), "{flight:?} in {case}");
        }
        for (landing, wanted) in run.landings.iter().zip(case["landings"].as_array().expect("landings")) {
            assert!(close(landing.centre, point(&wanted["centre"])) && (landing.width - wanted["width"].as_f64().expect("width")).abs() < 1e-9 && (landing.depth - wanted["depth"].as_f64().expect("depth")).abs() < 1e-9, "{landing:?} in {case}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_landing_shallower_than_the_stair_is_refused_for_an_l_turn() {
    let fixture: serde_json::Value = serde_json::from_str(TURNS).expect("the fixture is JSON");
    let mut rig = Rig::plan("stair", model());
    assert!(rig.key(GestureKey::Next).0);
    rig.click(1.0, 1.0);
    let step = rig.click(4.0, 1.0);
    let [ModelMutation::CreateStair(create)] = step.mutations.as_slice() else { panic!("one create-stair") };
    for case in fixture["landings"].as_array().expect("cases") {
        let mut stair = create.stair.clone();
        (stair.width, stair.landing_depth) = (case["width"].as_f64().expect("width"), case["depth"].as_f64().expect("depth"));
        let issue = semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::stair_issue(&rig.snapshot, &stair);
        assert_eq!(issue.is_some(), case["refused"].as_bool().expect("refused"), "{case}");
    }
}
