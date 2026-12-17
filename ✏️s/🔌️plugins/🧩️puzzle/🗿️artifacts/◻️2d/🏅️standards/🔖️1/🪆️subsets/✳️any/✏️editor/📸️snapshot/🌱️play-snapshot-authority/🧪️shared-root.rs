//! 🧪️ The play root obeys the shared-root laws: exact heap receipts, a deep unique result with empty caches, the source untouched, cancellation to empty at every cut and no progress on a grant one short.

use super::Puzzle2dPlaySnapshot;
use crate::Puzzle2dSnapshot;
use semio_framework_value::__private::snapshot_projection as projection;
use semio_framework_value::retained_clone::{self,SharedTypedRoot};
use semio_framework_value_clone_source_testing as fixture;
use semio_framework_value_testing_allocator as allocator;
use std::sync::Arc;

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/🧪️tests/shared-root-laws.rs"]
mod laws;
use laws::RootLaw;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("shared-root.json")).unwrap() }

fn snapshot() -> Puzzle2dSnapshot {
    let law = law();
    let (nodes, handles, every) = (law["nodeCount"].as_u64().unwrap(), law["handlesPerNode"].as_u64().unwrap(), law["edgeEvery"].as_u64().unwrap());
    let node = |i: u64| serde_json::json!({"id": format!("node-{i}"), "x": i as f64, "y": -(i as f64), "handles": (0..handles).map(|h| serde_json::json!({"id": format!("node-{i}-h{h}"), "angle": h as f64})).collect::<Vec<_>>()});
    let edge = |i: u64| serde_json::json!({"id": format!("edge-{i}"), "source": format!("node-{i}"), "target": format!("node-{}", i + 1), "gap": 0.0, "shift": 0.0});
    serde_json::from_value(serde_json::json!({"schema": law["schema"], "camera": law["camera"], "nodes": (0..nodes).map(node).collect::<Vec<_>>(), "edges": (0..nodes - 1).step_by(every as usize).map(edge).collect::<Vec<_>>()})).unwrap()
}

impl RootLaw for Puzzle2dPlaySnapshot {
    fn populated() -> Self {
        let root = Self::from_typed(snapshot());
        let value = root.value();
        let projection = root.board_projection();
        projection.json(value);
        projection.kind_catalogs(value);
        root.entity_index();
        root.handle_count();
        root
    }
    fn shared(&self) -> &Arc<Puzzle2dSnapshot> { &self.typed }
    fn caches_empty(&self) -> bool { self.value.get().is_none() && self.derived.get().is_none() }
    fn caches_filled(&self) -> bool {
        let projection = self.board_projection();
        self.value.get().is_some() && projection.is_projected() && projection.catalogs_resolved() && self.derived.get().is_some_and(|forms| forms.entity_index.get().is_some() && forms.handle_count.get().is_some())
    }
}

#[test]
fn play_root_typed_access_needs_empty_caches_and_an_unshared_arc() {
    let mut root = Puzzle2dPlaySnapshot::populated();
    let share = Arc::clone(&root.typed);
    assert!(root.typed_mut().is_none());
    root.forget_derived();
    assert!(root.typed_mut().is_none());
    drop(share);
    root.typed_mut().unwrap().camera.zoom = 4.0;
    assert_eq!(root.typed().camera.zoom, 4.0);
    root.value();
    assert!(root.typed_mut().is_none());
    root.forget_derived();
    assert!(root.typed_mut().is_some());
}

#[test]
fn play_root_cancels_resident_typed_clone_on_original_source() { laws::run::<Puzzle2dPlaySnapshot>(None, false) }

#[test]
fn play_root_cancels_at_each_cut_to_empty() { for cut in law()["cuts"].as_array().unwrap() { laws::run::<Puzzle2dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_cancels_inside_the_typed_pages() { for cut in law()["deepCuts"].as_array().unwrap() { laws::run::<Puzzle2dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_publishes_a_unique_deep_root_and_retires_it() { laws::run::<Puzzle2dPlaySnapshot>(None, true) }
