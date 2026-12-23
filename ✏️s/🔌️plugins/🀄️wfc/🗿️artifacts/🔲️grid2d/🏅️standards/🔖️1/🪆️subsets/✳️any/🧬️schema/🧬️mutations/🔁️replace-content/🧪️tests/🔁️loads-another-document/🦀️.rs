//! 🧪️ `replace-content` fixture — `🔁️loads-another-document`.
//!
//! Source of truth is the committed JSON quintet beside this file; this module only replays it.

use crate::mutations::Grid2dMutation;
use crate::schema::snapshot::Grid2dSnapshot;
use protocol::{ColdMutation, OpBinary};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/🦠️mutation/🔣️.json"));

fn snapshot(text: &str) -> Grid2dSnapshot {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes")
}

fn mutation() -> Grid2dMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

/// ▶️ One operation carries `before` to `after`, its single inverse carries it back, and the binary op round-trips.
#[test]
fn applies_and_inverts_exactly() {
    let before = snapshot(*BEFORE);
    let after = vcs::apply_mutation(&before, &mutation()).expect("applies").0;
    assert_eq!(after, snapshot(*AFTER));
    let inverse = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::inverse(&mutation(), &before).expect("inverts");
    assert_eq!(inverse.len(), 1);
    assert_eq!(vcs::apply_mutation(&after, &inverse[0]).expect("undoes").0, before);
    let bytes = mutation().encode_op().expect("encodes");
    assert_eq!(Grid2dMutation::decode_op(&bytes).expect("decodes"), mutation());
}
