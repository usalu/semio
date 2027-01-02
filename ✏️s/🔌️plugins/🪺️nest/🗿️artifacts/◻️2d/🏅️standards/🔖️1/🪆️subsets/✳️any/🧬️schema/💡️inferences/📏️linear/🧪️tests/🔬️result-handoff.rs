use super::*;

#[test]
fn completed_result_moves_original_rows_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/result-handoff.json")).unwrap();
    let plan = Nest2dLinearSnapshot { priority: Default::default(), gap: 0.0,
        curve: vec![[0.0, 0.0], [fixture["targetLength"].as_f64().unwrap(), 0.0]],
        elements: fixture["lengths"].as_array().unwrap().iter().enumerate().map(|(copy, number)| Nest2dLinearElement {
            part_id: "beam-α".into(), copy: copy as u32, start: [0.0, 0.0], end: [number.as_f64().unwrap(), 0.0], pinned_distance: None,
        }).collect(),
    };
    let demand = LinearSolve::result_handoff_demand();
    let full = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let mut wallet = semio_framework_value::AuthoringWallet::self_funded();
    let mut solve = LinearSolve::new(&plan).unwrap();
    let mut output = None;
    assert!(wallet.run(full, 1, |effect| solve.take_completed_result(&mut output, effect)).unwrap().unwrap().output.is_err());
    assert!(solve.advance(32));
    let placed = solve.result().placements.as_ptr();
    let missing = solve.result().unplaced.as_ptr();
    let part = solve.result().placements[0].instance.part_id.as_ptr();
    let mut occupied = Some(Nest2dLinearResult {
        placements: Vec::new(), unplaced: vec![Nest2dInstanceKey { part_id: "destination".into(), copy: 7 }],
    });
    let existing = occupied.as_ref().unwrap().unplaced.as_ptr();
    assert!(wallet.run(full, 1, |effect| solve.take_completed_result(&mut occupied, effect)).unwrap().unwrap().output.is_err());
    assert_eq!(occupied.as_ref().unwrap().unplaced.as_ptr(), existing);
    assert_eq!(solve.result().placements.as_ptr(), placed);
    let no_work = wallet.run(full, 0, |effect| solve.take_completed_result(&mut output, effect)).unwrap();
    assert!(no_work.is_none_or(|step| step.output.is_ok_and(|taken| taken.is_none())));
    assert!(output.is_none());
    let narrow = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..full };
    assert!(wallet.run(narrow, 1, |effect| solve.take_completed_result(&mut output, effect)).unwrap().unwrap().output.unwrap().is_none());
    assert!(output.is_none());
    assert_eq!(solve.result().placements.as_ptr(), placed);
    let taken = wallet.run(full, 1, |effect| solve.take_completed_result(&mut output, effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert_eq!((taken.copied_bytes, taken.retained_capacity_bytes), (demand.copy_bytes, 0));
    let result = output.take().unwrap();
    assert_eq!(result.placements.as_ptr(), placed);
    assert_eq!(result.unplaced.as_ptr(), missing);
    assert_eq!(result.placements[0].instance.part_id.as_ptr(), part);
    let expected = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
    assert_eq!(result.placements.iter().map(|row| row.instance.copy).collect::<Vec<_>>(), expected("placed"));
    assert_eq!(result.unplaced.iter().map(|key| key.copy).collect::<Vec<_>>(), expected("unplaced"));
    assert_eq!(solve.progress().0, solve.progress().1);
    assert!(solve.advance(1));
    assert!(solve.display_result().placements.is_empty());
    assert!(solve.preview_rows().next().is_none());
    assert!(wallet.run(full, 1, |effect| solve.take_completed_result(&mut output, effect)).unwrap().unwrap().output.is_err());
    assert!(output.is_none());
    let mut cancelled = LinearSolve::new(&plan).unwrap();
    assert!(cancelled.advance(32));
    cancelled.cancel();
    assert!(wallet.run(full, 1, |effect| cancelled.take_completed_result(&mut output, effect)).unwrap().unwrap().output.is_err());
    assert_eq!(cancelled.result(), &result);
    assert!(output.is_none());
}
