use crate::editor::bim::fixture::{room, Rig};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Shape;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

fn ends(rig: &Rig, wall: &str) -> ([f64; 2], [f64; 2]) {
    let (Axis::Line { start, end } | Axis::Arc { start, end, .. }) = &rig.snapshot.walls[wall].axis;
    ([start.x, start.y], [end.x, end.y])
}

#[semio_framework_async_macros::async_test]
async fn a_click_on_a_wall_parts_it_at_the_foot_of_the_pointer_in_one_split_wall() {
    let mut rig = Rig::plan("split-wall", room());
    let step = rig.down(2.0, 0.05);
    let [ModelMutation::SplitWall(split)] = step.mutations.as_slice() else { panic!("one split-wall, got {:?}", step.mutations) };
    assert!((split.t - 0.25).abs() < 1e-9 && split.id == "w-south", "{split:?}");
    assert_eq!(rig.snapshot.walls.len(), 5);
    assert_eq!(ends(&rig, "w-south"), ([0.0, 0.0], [2.0, 0.0]));
    assert_eq!(ends(&rig, &split.new_id), ([2.0, 0.0], [8.0, 0.0]), "the new half continues the old one");
}

#[semio_framework_async_macros::async_test]
async fn hovering_a_wall_shows_the_cut_and_leaves_the_model_alone() {
    let mut rig = Rig::plan("split-wall", room());
    let before = rig.snapshot.clone();
    rig.mv(4.0, 0.0);
    assert!(rig.shows(Shape::Path), "the cut across the wall is drawn");
    assert_eq!(rig.snapshot, before);
    rig.mv(4.0, 3.0);
    assert!(rig.preview.is_empty(), "away from every wall nothing shows");
}

#[semio_framework_async_macros::async_test]
async fn a_cut_at_an_end_is_refused_and_a_click_on_nothing_does_nothing() {
    let mut rig = Rig::plan("split-wall", room());
    let end = rig.down(0.0, 0.0);
    assert!(end.mutations.is_empty() && end.refused.is_some(), "an end of the wall is no place to split");
    let nothing = rig.down(4.0, 3.0);
    assert!(nothing.mutations.is_empty() && nothing.refused.is_none());
    assert_eq!(rig.snapshot.walls.len(), 4);
}

#[semio_framework_async_macros::async_test]
async fn two_splits_of_one_session_mint_different_ids() {
    let mut rig = Rig::plan("split-wall", room());
    rig.down(2.0, 0.0);
    rig.down(6.0, 0.0);
    assert_eq!(rig.snapshot.walls.len(), 6);
}

#[semio_framework_async_macros::async_test]
async fn the_cached_split_preview_answers_as_the_models_acceptance_does() {
    use semio_s_artifact_bim_model_coordination::editor::bim::gestures::split::{probe, splits};
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Surface, ToolContext};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{OpeningKind, Point2};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Opening;
    let mut snapshot = crate::editor::bim::fixture::placed();
    snapshot.openings.cold_insert("o-1".into(), Opening { host: "w-south".into(), kind: OpeningKind::Void { width: 1.0, height: 2.1 }, offset: 5.5, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, reveal_depth: None, reveal_material: None, name: "Opening 1".into() });
    let mut short = snapshot.walls["w-south"].clone();
    short.axis = Axis::Line { start: Point2 { x: 20.0, y: 0.0 }, end: Point2 { x: 20.0 + 1e-10, y: 0.0 } };
    snapshot.walls.cold_insert("w-short".into(), short);
    let inference = ModelInference::default();
    let mut context = ToolContext::new(&snapshot, &inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    let walls: Vec<String> = snapshot.walls.keys().cloned().collect();
    assert!(walls.len() >= 6);
    for identity in [None, Some(3)] {
        context.identity = identity;
        for wall in walls.iter().map(String::as_str).chain(["w-gone"]) {
            for t in [-0.5, 0.0, 1e-12, 1e-4, 0.2, 0.5, 0.7, 0.999, 1.0 - 1e-12, 1.0, 1.5] {
                assert_eq!(splits(&context, wall, t), context.accepts(&probe(wall, t)), "{wall} at {t} with identity {identity:?}");
            }
        }
    }
    let refused: Vec<&String> = walls.iter().filter(|wall| !context.accepts(&probe(wall, 0.5))).collect();
    assert!(refused.len() >= 2, "a wall that carries a component or is too short is refused at every cut: {refused:?}");
}
