//! 🧪️ `change-expression` fixture — the committed `2·x² + 7` becomes `x · 1/2` in one edit and undoes to itself.

use crate::standards::v1::subsets::equation::schema::mutations::change_expression::ChangeExpression;
use crate::{EquationDiff, EquationMutation, EquationSnapshot};

fn read<T: semio_framework_value::FromValue>(part: &str) -> T {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../➗️equation/🧪️tests/🧫️fixtures/🧬️mutations/🌳️change-expression/🧪️replaces").join(part).join("🔣️.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()));
    semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn applied(mutation: &EquationMutation, base: &EquationSnapshot) -> EquationSnapshot {
    let outcome = <EquationMutation as protocol::ColdMutation<EquationSnapshot>>::diff(mutation, base);
    protocol::apply_diff_cold(outcome.diff(), base).expect("applies")
}

#[semio_framework_async_macros::async_test]
async fn produces_the_committed_diff_and_after() {
    let (base, mutation): (EquationSnapshot, EquationMutation) = (read("📸️snapshot/⬅️before"), read("🦠️mutation"));
    let outcome = <EquationMutation as protocol::ColdMutation<EquationSnapshot>>::diff(&mutation, &base);
    assert_eq!(outcome.diff(), &read::<EquationDiff>("🔺️diff"));
    assert_eq!(applied(&mutation, &base), read::<EquationSnapshot>("📸️snapshot/➡️after"));
}

#[semio_framework_async_macros::async_test]
async fn inverse_restores_before() {
    let (base, mutation): (EquationSnapshot, EquationMutation) = (read("📸️snapshot/⬅️before"), read("🦠️mutation"));
    let undo = <EquationMutation as protocol::ColdMutation<EquationSnapshot>>::inverse(&mutation, &base).expect("inverse");
    assert_eq!(undo.len(), 1);
    assert_eq!(applied(&undo[0], &applied(&mutation, &base)), base);
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
}

#[semio_framework_async_macros::async_test]
async fn both_codecs_round_trip() {
    let mutation: EquationMutation = read("🦠️mutation");
    let line = protocol::OpText::print_op(&mutation);
    assert_eq!(<EquationMutation as protocol::OpText>::parse_op(&line).expect("text"), mutation);
    let bytes = protocol::OpBinary::encode_op(&mutation).expect("binary");
    assert_eq!(<EquationMutation as protocol::OpBinary>::decode_op(&bytes).expect("binary"), mutation);
}

#[semio_framework_async_macros::async_test]
async fn reused_labels_are_refused() {
    let base: EquationSnapshot = read("📸️snapshot/⬅️before");
    let EquationMutation::ChangeExpression(mut payload) = read::<EquationMutation>("🦠️mutation") else { panic!("payload") };
    payload.next_label = 8;
    let outcome = <EquationMutation as protocol::ColdMutation<EquationSnapshot>>::diff(&EquationMutation::ChangeExpression(ChangeExpression { ..payload }), &base);
    assert_eq!(outcome.messages()[0].code.0, "mutation.invariant");
    assert_eq!(outcome.diff(), &EquationDiff::default());
}
