use semio_s_artifact_bim_model_bim::editor::bim::fixture::room;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::corner::cornered;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2};

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn two_walls_meet_in_a_corner_as_the_fixture_says() {
    let point = |value: &serde_json::Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("the fixture is JSON");
    for case in fixture["corners"].as_array().expect("cases") {
        let mut model = room();
        let template = model.walls.values().next().cloned().expect("a wall");
        model.walls.cold_clear();
        for (index, id) in ["a", "b"].iter().enumerate() {
            let [start, end] = [point(&case["walls"][index][0]), point(&case["walls"][index][1])];
            let mut wall = template.clone();
            wall.axis = Axis::Line { start: Point2 { x: start[0], y: start[1] }, end: Point2 { x: end[0], y: end[1] } };
            model.walls.cold_insert((*id).into(), wall);
        }
        let found = cornered(&model, ("a", point(&case["press"][0])), ("b", point(&case["press"][1])));
        if let Some(code) = case["code"].as_str() {
            assert_eq!(found.err(), Some(code), "{case}");
            continue;
        }
        let after = found.expect("a corner").iter().fold(model, |model, mutation| apply_model_mutation(&model, mutation).expect("a trim applies"));
        for (index, id) in ["a", "b"].iter().enumerate() {
            let Axis::Line { start, end } = &after.walls[*id].axis else { panic!("a straight wall") };
            assert_eq!([[start.x, start.y], [end.x, end.y]], [point(&case["after"][index][0]), point(&case["after"][index][1])], "{case}");
        }
    }
}
