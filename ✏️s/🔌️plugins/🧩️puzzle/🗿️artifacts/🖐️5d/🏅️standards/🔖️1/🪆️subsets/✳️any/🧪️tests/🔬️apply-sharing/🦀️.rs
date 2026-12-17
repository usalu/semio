//! 🔬️ A puzzle 5d diff installs only the fields it changes: untouched collections keep their storage. Twins: `◻️2d/…/🧪️tests/🔬️apply-sharing`.

use crate::standards::v1::subsets::any::examples;
use crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl;
use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::diff::Puzzle5dDiff;
use crate::Puzzle5dSnapshot;
use semio_plugin::ExampleSourceBody;

/// 🧬️ The largest self-contained shipped example's snapshot, so every collection has rows whose addresses can be pinned.
fn populated() -> Puzzle5dSnapshot {
    examples().iter().filter_map(|source| match source.body() {
        ExampleSourceBody::Deferred { source_suffix, source: authored, .. } if !source_suffix.ends_with(".digest") => parse_dsl(std::str::from_utf8(authored).expect("UTF-8 example")).ok(),
        _ => None,
    }).max_by_key(|snapshot| snapshot.parts.len() + snapshot.fasteners.len()).expect("an example parses")
}

/// 📍️ A label-only diff leaves parts, fasteners, volumes and meta in place and equals the whole-clone result.
#[test]
fn a_label_diff_keeps_untouched_collections_in_place() {
    let mut snapshot = populated();
    assert!(!snapshot.parts.is_empty());
    let expected = Puzzle5dSnapshot { label: Some("sharing".into()), ..snapshot.clone() };
    let parts = snapshot.parts.iter().next().map(|row| row as *const _);
    let fasteners = snapshot.fasteners.iter().next().map(|row| row as *const _);
    let diff = Puzzle5dDiff { label: Some(expected.label.clone()), ..Default::default() };
    protocol::apply_diff_cold_into(&diff, &mut snapshot).expect("label diff applies");
    assert_eq!(snapshot.parts.iter().next().map(|row| row as *const _), parts);
    assert_eq!(snapshot.fasteners.iter().next().map(|row| row as *const _), fasteners);
    assert!(snapshot == expected);
}

/// 🧼️ An empty diff changes nothing and moves nothing.
#[test]
fn an_empty_diff_moves_nothing() {
    let mut snapshot = populated();
    let before = snapshot.clone();
    let parts = snapshot.parts.iter().next().map(|row| row as *const _);
    protocol::apply_diff_cold_into(&Puzzle5dDiff::default(), &mut snapshot).expect("empty diff applies");
    assert_eq!(snapshot.parts.iter().next().map(|row| row as *const _), parts);
    assert!(snapshot == before);
}
