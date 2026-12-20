//! 🧪️ `delete-generation` fixture — `🚫️removes-the-selected-generation-2-and-falls-back-to-generation-1`.
//!
//! `delete-generation`'s diff builder folds a `GenerationMutation::Remove` in — and because the removed generation was the SELECTED one, the play state re-points the selection at the first surviving generation, which the committed diff must therefore carry.
//!
//! Source of truth is the committed JSON quintet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
use semio_s_artifact_procedural_2d_model::diff::Generation2dDiffRead;
use semio_s_artifact_procedural_2d_mutations::inverse_generation2d_mutation;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;

use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/➖delete-generation/🚫️removes/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/➖delete-generation/🚫️removes/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/➖delete-generation/🚫️removes/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/➖delete-generation/🚫️removes/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/➖delete-generation/🚫️removes/🎯️outcome/🔣️.json"));

fn before() -> Generation2dSnapshotRead {
    Generation2dSnapshotRead::new(semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes"))
}
fn expected_after() -> Generation2dSnapshotRead {
    Generation2dSnapshotRead::new(semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes"))
}
struct Retired(Option<Generation2dMutation>);
impl std::ops::Deref for Retired {
    type Target = Generation2dMutation;
    fn deref(&self) -> &Generation2dMutation {
        self.0.as_ref().expect("retired mutation guard holds its mutation until drop")
    }
}
impl Drop for Retired {
    fn drop(&mut self) {
        if let Some(mutation) = self.0.take() {
            mutation.retire_cold();
        }
    }
}
fn mutation() -> Retired {
    Retired(Some(semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")))
}
fn raised_diff(base: &Generation2dSnapshot) -> (Generation2dDiffRead, Vec<protocol::MutationMessage>) {
    let (diff, messages) = <Generation2dMutation as protocol::ColdMutation<Generation2dSnapshot>>::diff(&mutation(), base).into_parts();
    (Generation2dDiffRead::new(diff), messages)
}

/// ▶️ The mutation carries `before` to exactly the committed `after`.
#[test]
fn applies_to_committed_after() {
    let mut snapshot = before();
    apply_generation2d_mutation(&mut snapshot, &mutation()).expect("delete-generation applies to its committed before-snapshot");
    assert_eq!(snapshot, expected_after(), "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: applied state differs from committed after-snapshot");
}

/// ↩️ Applying the mutation then its inverse restores `before` exactly.
#[test]
fn inverse_restores_before() {
    let base = before();
    let mutation = mutation();
    let inverse = inverse_generation2d_mutation(&base, &mutation).expect("valid retained mutation inverse fixture");
    let mut snapshot = Generation2dSnapshotRead::new((*base).clone());
    apply_generation2d_mutation(&mut snapshot, &mutation).expect("forward applies");
    for step in inverse.iter().rev() {
        apply_generation2d_mutation(&mut snapshot, step).expect("inverse step applies");
    }
    for step in inverse {
        step.retire_cold();
    }
    assert_eq!(snapshot, base, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots are already canonical: decode→encode is a fixed point.
#[test]
fn committed_json_is_canonical() {
    for (side, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded = Generation2dSnapshotRead::new(semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes"));
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&*decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: committed {side} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&*mutation())).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str((*MUTATION)).expect("mutation reparses");
    assert_eq!(reencoded, original, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome — status AND every diagnostic this mutation's own diff builder raises —
/// matches what the mutation actually produces.
#[test]
fn declared_outcome_holds() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    let status = outcome.get("status").and_then(serde_json::Value::as_str).expect("outcome carries a status");
    let declared: Vec<(String, String)> =
        outcome.get("messages").and_then(serde_json::Value::as_array).map(|rows| rows.iter().map(|row| (row["level"].as_str().unwrap_or_default().to_string(), row["code"].as_str().unwrap_or_default().to_string())).collect()).unwrap_or_default();
    let base = before();
    let (_delta, messages) = raised_diff(&base);
    let produced: Vec<(String, String)> = messages
        .iter()
        .map(|message| {
            let level = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&message.level)).expect("severity encodes");
            (level.as_str().unwrap_or_default().to_string(), message.code.0.clone())
        })
        .collect();
    assert_eq!(produced, declared, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: raised diagnostics differ from the committed 🎯️outcome messages");
    let mut snapshot = Generation2dSnapshotRead::new((*base).clone());
    let applied = apply_generation2d_mutation(&mut snapshot, &mutation()).is_ok();
    match status {
        "applied" => {
            assert!(applied, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: declared applied but the mutation was rejected");
            assert_ne!(snapshot, base, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: declared applied but the snapshot came back unchanged");
        }
        "rejected" => {
            assert_eq!(snapshot, base, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: a rejected mutation must leave the snapshot untouched");
        }
        other => panic!("delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: unknown outcome status {other:?}"),
    }
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — the single most
/// load-bearing assertion in the fixture: it pins WHICH collections and fields `delete-generation` is
/// allowed to touch, not merely that the end state matches.
#[test]
fn produces_committed_diff() {
    let base = before();
    let (delta, _messages) = raised_diff(&base);
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&*delta)).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff decodes");
    assert_eq!(produced, committed, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: produced diff differs from the committed 🔺️diff/🔣️.json");
}

/// 🔣️ The committed diff is itself canonical and decodes to the artifact's own diff type.
#[test]
fn committed_diff_is_canonical() {
    let decoded = Generation2dDiffRead::new(semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes"));
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&*decoded)).expect("diff re-encodes");
    let original: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff reparses");
    assert_eq!(reencoded, original, "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields the committed `after` — the diff is a
/// complete description of what `delete-generation` changed, not a summary of it.
#[test]
fn committed_diff_applies_to_after() {
    let decoded = Generation2dDiffRead::new(semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes"));
    let produced = Generation2dSnapshotRead::new(
        protocol::apply_diff_cold(&*decoded, &before()).expect("committed diff applies to the before-snapshot"),
    );
    assert_eq!(produced, expected_after(), "delete-generation/removes-the-selected-generation-2-and-falls-back-to-generation-1: committed diff did not carry before to after");
}

/// ⚖️ The inverse steps' diffs sum, by `absorb`, to the negative of the forward diff and carry the after-state back to `before`.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&*mutation(), &before()).await;
}
