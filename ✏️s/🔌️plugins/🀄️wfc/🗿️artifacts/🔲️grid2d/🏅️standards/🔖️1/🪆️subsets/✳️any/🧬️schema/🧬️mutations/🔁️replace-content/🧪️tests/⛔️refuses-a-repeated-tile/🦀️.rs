//! 🧪️ `replace-content` fixture — `⛔️refuses-a-repeated-tile`.
//!
//! Source of truth is the committed JSON quintet beside this file; this module only replays it.

use crate::mutations::Grid2dMutation;
use crate::schema::snapshot::Grid2dSnapshot;
use protocol::ColdMutation;
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/🦠️mutation/🔣️.json"));

fn snapshot(text: &str) -> Grid2dSnapshot {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes")
}

fn mutation() -> Grid2dMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

/// ⛔️ Content that repeats a tile is refused and changes nothing.
#[test]
fn is_refused_and_changes_nothing() {
    let before = snapshot(*BEFORE);
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&mutation(), &before);
    assert!(outcome.messages().iter().any(|message| message.code.as_str() == "mutation.invariant"), "{:?}", outcome.messages());
    assert_eq!(vcs::apply_mutation(&before, &mutation()).map(|(state, _)| state).unwrap_or_else(|_| before.clone()), snapshot(*AFTER));
}
