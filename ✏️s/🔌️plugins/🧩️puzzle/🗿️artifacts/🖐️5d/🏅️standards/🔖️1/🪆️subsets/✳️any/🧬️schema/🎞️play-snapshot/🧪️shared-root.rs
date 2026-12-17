//! 🧪️ The 5d play root obeys the shared-root laws with both caches: exact heap receipts, a deep unique result with empty caches, the source untouched, cancellation to empty at every cut, no progress on a grant one short, and an edit on a base whose two caches are filled. Unmounted until the 5d typed-root adapter lands; see the 5d emission plan.

use super::Puzzle5dPlaySnapshot;
use crate::Puzzle5dSnapshot;
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart;
use semio_framework_value::__private::snapshot_projection as projection;
use semio_framework_value::retained_clone::{self,SharedTypedRoot};
use semio_framework_value_clone_source_testing as fixture;
use semio_framework_value_testing_allocator as allocator;
use std::sync::Arc;

#[path = "../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/🧪️tests/shared-root-laws.rs"]
mod laws;
use laws::RootLaw;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("shared-root.json")).unwrap() }

fn snapshot_of(parts: u64) -> Puzzle5dSnapshot {
    let law = law();
    let every = law["fastenerEvery"].as_u64().unwrap();
    let part = |i: u64| -> Puzzle5dPart { serde_json::from_value(serde_json::json!({"id": format!("part-{i}"), "label": format!("Part {i}")})).unwrap() };
    let fastener = |i: u64| serde_json::from_value(serde_json::json!({"id": format!("fastener-{i}"), "source": format!("part-{i}"), "target": format!("part-{}", i + 1)})).unwrap();
    let mut shot = Puzzle5dSnapshot::default();
    shot.domain = law["domain"].as_str().unwrap().to_string();
    shot.parts = (0..parts).map(part).collect::<Vec<_>>().into();
    shot.fasteners = (0..parts - 1).step_by(every as usize).map(fastener).collect();
    shot
}

fn snapshot() -> Puzzle5dSnapshot { snapshot_of(law()["partCount"].as_u64().unwrap()) }

impl RootLaw for Puzzle5dPlaySnapshot {
    fn populated() -> Self {
        let root = Self::from_typed(snapshot());
        root.value();
        root.projection_with(|typed| semio_framework_value::ToValue::to_value(typed));
        root
    }
    fn shared(&self) -> &Arc<Puzzle5dSnapshot> { &self.typed }
    fn caches_empty(&self) -> bool { self.value.get().is_none() && self.projection.get().is_none() }
    fn caches_filled(&self) -> bool { self.value.get().is_some() && self.projection.get().is_some() }
}

#[test]
fn play_root_typed_access_needs_empty_caches_and_an_unshared_arc() {
    let mut root = Puzzle5dPlaySnapshot::populated();
    let share = Arc::clone(&root.typed);
    assert!(root.typed_mut().is_none(), "shared and filled");
    root.forget_derived();
    assert!(root.caches_empty());
    assert!(root.typed_mut().is_none(), "shared and empty");
    drop(share);
    root.typed_mut().expect("unique and empty").domain = "changed".to_string();
    assert_eq!(root.typed().domain, "changed");
    root.value();
    assert!(root.typed_mut().is_none(), "unique with only the value cell filled");
    root.forget_derived();
    root.projection_with(|typed| semio_framework_value::ToValue::to_value(typed));
    assert!(root.typed_mut().is_none(), "unique with only the projection cell filled");
    root.forget_derived();
    assert!(root.typed_mut().is_some());
}

#[test]
fn an_edit_on_a_base_with_both_caches_filled_publishes_an_empty_root_and_leaves_the_base_filled() {
    let base = Puzzle5dPlaySnapshot::populated();
    let (value, projection) = (base.value().clone(), base.projection_with(|_| unreachable!("filled")).clone());
    let edited = snapshot_of(law()["editedPartCount"].as_u64().unwrap());
    let post = Puzzle5dPlaySnapshot::from_shared_typed(Arc::new(edited.clone()));
    assert!(post.caches_empty() && base.caches_filled());
    assert_ne!(post.typed(), base.typed());
    assert_eq!(post.value(), &semio_framework_value::ToValue::to_value(&edited));
    assert_ne!(post.value(), base.value());
    assert_eq!((base.value(), base.projection_with(|_| unreachable!("filled"))), (&value, &projection));
}

#[test]
fn play_root_cancels_resident_typed_clone_on_original_source() { laws::run::<Puzzle5dPlaySnapshot>(None, false) }

#[test]
fn play_root_cancels_at_each_cut_to_empty() { for cut in law()["cuts"].as_array().unwrap() { laws::run::<Puzzle5dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_cancels_inside_the_typed_pages() { for cut in law()["deepCuts"].as_array().unwrap() { laws::run::<Puzzle5dPlaySnapshot>(Some(cut.as_u64().unwrap() as usize), false) } }

#[test]
fn play_root_publishes_a_unique_deep_root_and_retires_it() { laws::run::<Puzzle5dPlaySnapshot>(None, true) }
