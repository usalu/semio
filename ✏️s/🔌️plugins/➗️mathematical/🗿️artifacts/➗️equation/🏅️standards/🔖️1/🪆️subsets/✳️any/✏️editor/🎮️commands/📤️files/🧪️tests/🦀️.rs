//! 🧪️ An imported file becomes one edit of concrete kinds that reaches the file's equation.

use super::*;

const EQUATION: &str = include_str!("../../../../🚪️io/🧫️fixtures/🧮️equation.json");

fn applied(mut snapshot: EquationSnapshot, mutations: &[EquationMutation]) -> EquationSnapshot {
    for mutation in mutations {
        let outcome = <EquationMutation as protocol::ColdMutation<EquationSnapshot>>::diff(mutation, &snapshot);
        snapshot = protocol::apply_diff_cold(outcome.diff(), &snapshot).expect("applies");
    }
    snapshot
}

#[semio_framework_async_macros::async_test]
async fn a_json_import_reaches_the_file_and_repeats_as_nothing() {
    let start = EquationSnapshot::default();
    let (mutations, losses) = import_mutations(&start, "equation.json", EQUATION.as_bytes()).expect("import");
    assert!(losses.is_empty());
    let next = applied(start, &mutations);
    let expected = semio_framework_pack_json::parse(EQUATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let written = semio_framework_pack_json::parse(&semio_framework_pack_json::to_json_string(&equation_carrier_snapshot(&next)), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("carrier");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&written, &expected));
    assert!(import_mutations(&next, "equation.json", EQUATION.as_bytes()).expect("again").0.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_formula_import_changes_only_the_expression() {
    let start = EquationSnapshot::default();
    let (mutations, _) = import_mutations(&start, "f.tex", b"x^{2} - 1").expect("import");
    assert!(matches!(mutations.as_slice(), [EquationMutation::ChangeExpression(_)]), "{mutations:?}");
    let next = applied(start.clone(), &mutations);
    assert_eq!((&next.graph, &next.geometry), (&start.graph, &start.geometry));
}

#[semio_framework_async_macros::async_test]
async fn unreadable_files_are_refused() {
    assert!(import_mutations(&EquationSnapshot::default(), "picture.png", b"x").is_err());
    assert!(opened_file_bytes("data:text/plain;base64").is_err());
}
