//! 🔬️ A puzzle 2d diff installs only the fields it changes: untouched collections keep their storage. Twins: `🖐️5d/…/🧪️tests/🔬️apply-sharing`.

use crate::standards::v1::subsets::any::examples;
use crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl;
use crate::standards::v1::subsets::any::schema::records::Puzzle2dCamera;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use crate::Puzzle2dSnapshot;
use semio_plugin::ExampleSourceBody;

/// 🧬️ The largest shipped example's snapshot, so every collection has rows whose addresses can be pinned.
fn populated() -> Puzzle2dSnapshot {
    examples().iter().filter_map(|source| match source.body() {
        ExampleSourceBody::Deferred { source: authored, .. } => parse_dsl(std::str::from_utf8(authored).expect("UTF-8 example")).ok(),
        _ => None,
    }).max_by_key(|snapshot| snapshot.nodes.len() + snapshot.edges.len()).expect("an example parses")
}

/// 📍️ A camera-only diff leaves nodes, edges, regions and meta in place and equals the whole-clone result.
#[test]
fn a_camera_diff_keeps_untouched_collections_in_place() {
    let mut snapshot = populated();
    assert!(!snapshot.nodes.is_empty() && !snapshot.edges.is_empty());
    let expected = Puzzle2dSnapshot { camera: Puzzle2dCamera { x: 7.0, y: -3.0, zoom: 2.5 }, ..snapshot.clone() };
    let nodes = snapshot.nodes.iter().next().map(|row| row as *const _);
    let edges = snapshot.edges.iter().next().map(|row| row as *const _);
    let diff = Puzzle2dDiff { camera: Some(expected.camera.clone()), ..Default::default() };
    protocol::apply_diff_cold_into(&diff, &mut snapshot).expect("camera diff applies");
    assert_eq!(snapshot.nodes.iter().next().map(|row| row as *const _), nodes);
    assert_eq!(snapshot.edges.iter().next().map(|row| row as *const _), edges);
    assert!(snapshot == expected);
}

/// 🧼️ An empty diff changes nothing and moves nothing.
#[test]
fn an_empty_diff_moves_nothing() {
    let mut snapshot = populated();
    let before = snapshot.clone();
    let nodes = snapshot.nodes.iter().next().map(|row| row as *const _);
    protocol::apply_diff_cold_into(&Puzzle2dDiff::default(), &mut snapshot).expect("empty diff applies");
    assert_eq!(snapshot.nodes.iter().next().map(|row| row as *const _), nodes);
    assert!(snapshot == before);
}
