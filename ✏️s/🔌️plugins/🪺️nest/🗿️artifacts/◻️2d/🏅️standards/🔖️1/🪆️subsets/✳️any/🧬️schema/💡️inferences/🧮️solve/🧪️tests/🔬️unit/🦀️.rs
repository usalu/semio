//! 🧪️ The solve: complete, deterministic, cancellable, keeping pins.

use super::*;

fn square(id: &str, side: f64, quantity: u32) -> Nest2dPart {
    let line = |to| Nest2dSegment::Line(Nest2dLineSegment { to });
    Nest2dPart { id: id.into(), outline: Nest2dContour { start: [0.0, 0.0], segments: vec![line([side, 0.0]), line([side, side]), line([0.0, side])] }, quantity, ..Default::default() }
}

fn document() -> Arc<Nest2dSnapshot> {
    let sheet = Nest2dStock { id: "sheet".into(), outline: Nest2dStockOutline::Rectangle(Nest2dRectangle { width: 100.0, height: 100.0 }), quantity: 1, ..Default::default() };
    let pin = Nest2dPlacement { part_id: "tile".into(), copy: 2, stock_id: "sheet".into(), stock_copy: 0, pose: Nest2dPose { x: 50.0, y: 50.0, angle: 0.0, mirrored: false }, pinned: true };
    Arc::new(Nest2dSnapshot { parts: vec![square("tile", 20.0, 3)], stock: vec![sheet], rules: Nest2dRules { objective: Nest2dObjective::MinimiseCount, ..Default::default() }, placements: vec![pin], ..Default::default() })
}

#[test]
fn a_solve_places_everything_around_the_pins_the_same_way_twice() {
    let result = solve(document(), &mut || false).expect("solves").expect("not cancelled");
    assert_eq!(result.metrics.placed_count, 3);
    assert_eq!(result.metrics.unplaced_count, 0);
    assert!(result.violations.is_empty(), "{:?}", result.violations);
    assert_eq!(result.placements[2], document().placements[0]);
    assert_eq!(solve(document(), &mut || false).expect("solves"), Some(result));
}

#[test]
fn a_cancelled_solve_answers_nothing() {
    assert_eq!(solve(document(), &mut || true).expect("admits"), None);
}

#[test]
fn an_empty_problem_is_refused() {
    let mut empty = (*document()).clone();
    empty.parts.clear();
    empty.placements.clear();
    assert!(solve(Arc::new(empty), &mut || false).is_err());
}

#[test]
fn the_declared_inference_is_the_solve_and_stops_when_the_caller_refuses_to_continue() {
    use protocol::{Inference, InferenceSpec};
    assert_eq!(Nest2dSolveResult::inference_schema_id(), inference_descriptors()[0].id);
    let document = Nest2dSnapshot::default();
    let refused = Nest2dSolveResult::infer_checkpointed(&document, &mut || Err(ValueError::new(ValueRefusalKind::InvalidValue, "stop")));
    assert!(refused.is_err());
}
