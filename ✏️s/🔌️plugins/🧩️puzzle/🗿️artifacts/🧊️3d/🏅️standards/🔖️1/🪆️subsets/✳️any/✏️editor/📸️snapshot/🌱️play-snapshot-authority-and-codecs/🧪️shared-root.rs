//! 🧪️ The 3d play root obeys the shared-root laws: exact heap receipts, a deep unique result with an empty host view, the source untouched, cancellation to empty at every cut, no progress on a grant one short, and an edit on a base with a filled cache. Unmounted until the 3d typed-root adapter lands; see the 3d emission plan.

use super::Puzzle3dPlaySnapshot;
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_framework_value::__private::snapshot_projection as projection;
use semio_framework_value::retained_clone::{self,SharedTypedRoot};
use semio_framework_value_clone_source_testing as fixture;
use semio_framework_value_testing_allocator as allocator;
use std::sync::Arc;

#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/🧪️tests/shared-root-laws.rs"]
mod laws;
use laws::RootLaw;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("shared-root.json")).unwrap() }

fn snapshot_of(objects: u64) -> Puzzle3dSnapshot {
    let law = law();
    let (vertices, every) = (law["verticesPerObject"].as_u64().unwrap(), law["attractionEvery"].as_u64().unwrap());
    let object = |i: u64| serde_json::json!({"id": format!("object-{i}"), "label": format!("Object {i}"), "anchor": "derived", "origin": [i as f64, -(i as f64), 1.0], "scale": [2, 3, 4], "vortices": (0..vertices).map(|v| serde_json::json!({"id": format!("v{v}"), "label": format!("Vortex {v}"), "position": [v as f64, 0.0, 1.0]})).collect::<Vec<_>>()});
    let attraction = |i: u64| serde_json::json!({"id": format!("attraction-{i}"), "attracting": format!("object-{i}:v0"), "attracted": format!("object-{}:v0", i + 1), "x": 0.5, "y": -0.5});
    serde_json::from_value(serde_json::json!({"schema": law["schema"], "domain": law["domain"], "objects": (0..objects).map(object).collect::<Vec<_>>(), "attractions": (0..objects - 1).step_by(every as usize).map(attraction).collect::<Vec<_>>()})).unwrap()
}

fn snapshot() -> Puzzle3dSnapshot { snapshot_of(law()["objectCount"].as_u64().unwrap()) }

impl RootLaw for Puzzle3dPlaySnapshot {
    fn populated() -> Self {
        let root = Self::from_typed(snapshot());
        root.value();
        root
    }
    fn shared(&self) -> &Arc<Puzzle3dSnapshot> { &self.typed }
    fn caches_empty(&self) -> bool { self.value.get().is_none() }
    fn caches_filled(&self) -> bool { self.value.get().is_some() }
}

#[test]
fn play_root_typed_access_needs_an_empty_view_and_an_unshared_arc() {
    let mut root = Puzzle3dPlaySnapshot::populated();
    let share = Arc::clone(&root.typed);
    assert!(root.typed_mut().is_none(), "shared and filled");
    root.forget_derived();
    assert!(root.caches_empty());
    assert!(root.typed_mut().is_none(), "shared and empty");
    drop(share);
    *root.typed_mut().expect("unique and empty") = Puzzle3dSnapshot::default();
    assert_eq!(root.typed(), &Puzzle3dSnapshot::default());
    root.value();
    assert!(root.typed_mut().is_none(), "unique and filled");
    root.forget_derived();
    assert!(root.typed_mut().is_some());
}

#[test]
fn an_edit_on_a_base_with_a_filled_view_publishes_an_empty_root_and_leaves_the_base_filled() {
    let base = Puzzle3dPlaySnapshot::populated();
    let before = base.value().clone();
    let edited = snapshot_of(law()["editedObjectCount"].as_u64().unwrap());
    let post = Puzzle3dPlaySnapshot::from_shared_typed(Arc::new(edited.clone()));
    assert!(post.caches_empty() && base.caches_filled());
    assert_ne!(post.typed(), base.typed());
    assert_eq!(post.value(), &semio_framework_value::ToValue::to_value(&edited));
    assert_ne!(post.value(), base.value());
    assert_eq!(base.value(), &before);
}

#[test]
fn play_root_cancels_resident_typed_clone_on_original_source() { laws::run::<Puzzle3dPlaySnapshot>(None, false) }

#[test]
fn play_root_cancels_at_each_cut_to_empty() { for cut in law()["cuts"].as_array().unwrap() { laws::run::<Puzzle3dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_cancels_inside_the_typed_pages() { for cut in law()["deepCuts"].as_array().unwrap() { laws::run::<Puzzle3dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_publishes_a_unique_deep_root_and_retires_it() { laws::run::<Puzzle3dPlaySnapshot>(None, true) }
