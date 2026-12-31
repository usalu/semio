//! 🧪️ The shared bent-rail example and its deterministic Curve solve.
#[test]
fn curve_example_round_trips_and_solves_to_the_shared_distances() {
    let document = crate::examples::curved_rails::document();
    crate::schema::snapshot::validate_snapshot(&document).unwrap();
    let text = pack::snapshot::ArtifactDsl::print_dsl(&document);
    let parsed = <crate::Nest2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap();
    assert_eq!(parsed, document);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let plan = document.rules.linear.as_ref().unwrap();
    let mut solve = crate::inferences::linear::LinearSolve::new(plan).unwrap();
    while !solve.advance(1) {}
    assert_eq!(solve.result().placements.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture["distances"].as_array().unwrap().iter().map(|row| row.as_f64().unwrap()).collect::<Vec<_>>());
    assert_eq!(solve.result().unplaced.len(), fixture["unplaced"].as_u64().unwrap() as usize);
    assert!(crate::schema::snapshot::linear_result_matches(plan, solve.result()));
}
