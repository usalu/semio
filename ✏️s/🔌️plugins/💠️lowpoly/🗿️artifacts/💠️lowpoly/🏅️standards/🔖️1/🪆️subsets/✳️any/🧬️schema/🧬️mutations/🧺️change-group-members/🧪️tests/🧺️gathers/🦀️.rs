//! 🧪️ `change-group-members` fixture — `🧺️gathers`: the committed JSON quintet held to every single-row-inverse law.

use semio_s_artifact_lowpoly_lowpoly_mut_laws as laws;

const BEFORE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧺️change-group-members/🧺️gathers/📸️snapshot/⬅️before/🔣️.json");
const AFTER: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧺️change-group-members/🧺️gathers/📸️snapshot/➡️after/🔣️.json");
const MUTATION: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧺️change-group-members/🧺️gathers/🦠️mutation/🔣️.json");
const DIFF: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧺️change-group-members/🧺️gathers/🔺️diff/🔣️.json");
const OUTCOME: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧺️change-group-members/🧺️gathers/🎯️outcome/🔣️.json");

#[test]
fn applies_to_committed_after() {
    laws::forward(BEFORE, MUTATION, AFTER, DIFF);
}

#[test]
fn inverse_restores_before() {
    laws::inverse_restores(BEFORE, MUTATION);
}

#[test]
fn declared_outcome_holds() {
    laws::declared_outcome(BEFORE, MUTATION, OUTCOME);
}

#[test]
fn committed_json_is_canonical() {
    laws::canonical(BEFORE, AFTER, MUTATION, Some(DIFF));
}

#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let (before, mutation) = laws::decode_case(BEFORE, MUTATION);
    semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &before).await;
}
