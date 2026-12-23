//! 🧪️ `replace-fill` fixture — `🌈️flattens`: a solid colour replaces a gradient and the undo restores the original bytes.

use crate::schema::diff::SemioDrawingDiff;
use crate::schema::mutations::SemioDrawingMutation;
use crate::schema::snapshot::SemioDrawingSnapshot;
use protocol::{ColdMutation, Mutation};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/🎯️outcome/🔣️.json"));

fn before() -> SemioDrawingSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("gradient before snapshot decodes")
}
fn expected_after() -> SemioDrawingSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("gradient after snapshot decodes")
}
fn mutation() -> SemioDrawingMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("gradient mutation decodes")
}

fn bytes(snapshot: &SemioDrawingSnapshot) -> Vec<u8> {
    semio_framework_pack_json::to_json_string(snapshot).into_bytes()
}

/// ↩️ Gradient to solid and back: the diff and the after-snapshot are the committed ones and the undo is byte-exact.
#[semio_framework_async_macros::async_test]
async fn a_solid_fill_replaces_the_gradient_and_the_undo_restores_the_original_bytes() {
    let base = before();
    let mutation = mutation();
    assert!(OUTCOME.contains("applied"));
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    let outcome = <SemioDrawingMutation as ColdMutation<SemioDrawingSnapshot>>::diff(&mutation, &base);
    let committed: SemioDrawingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("gradient diff decodes");
    assert_eq!(outcome.diff(), &committed);
    let replaced = protocol::apply_diff_cold(outcome.diff(), &base).expect("replace-fill applies");
    assert_eq!(replaced, expected_after());
    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut current = replaced;
    for step in undo.iter().rev() {
        current = protocol::apply_diff_cold(step.diff(&current).diff(), &current).expect("the undo applies");
    }
    assert_eq!(bytes(&current), bytes(&base));
}
