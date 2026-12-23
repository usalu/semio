//! 🌳️ Child projections of a leased snapshot refuse foreign issuers, stale authority and a replaced root.
use super::*;
use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor, ChildSlotSelection, ChildSlotSpec};
use store::SnapshotReadRegistryHandle;
use store::os_store::snapshot_read::SnapshotRead;
use std::sync::Arc;

#[derive(Debug)]
struct Parent;
impl ArtifactCompositionFields for Parent {
    fn child_slots() -> &'static [ChildSlotSpec] {
        &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }]
    }
    fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
        visitor.step()?;
        visitor.child("members", ChildRefFields { child_id: "child", artifact_id: "artifact", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
    }
}

#[test]
fn typed_projection_borrows_the_exact_current_lease() {
    let registry = SnapshotReadRegistryHandle::new();
    let owner = Arc::new(Parent);
    let foreign_registry = SnapshotReadRegistryHandle::new();
    assert!(foreign_registry.publish_authority(7, [9; 32]));
    assert!(registry.publish_authority(7, [9; 32]));
    let lease = registry.try_issue(owner.clone()).unwrap();
    let current = owner.clone();
    let foreign = Arc::new(Parent);
    let read = SnapshotRead::new_captured(owner, lease, 7, [9; 32]);
    fn project(parent: &Parent) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(parent).map_err(|_| plugin_sdk_fault("invalid fixture"))
    }
    assert!(project_child_read(&read, read.belongs_to(&foreign_registry), current.as_ref(), 7, [9; 32], project).is_err());
    assert!(project_child_read(&read, read.belongs_to(&registry), foreign.as_ref(), 7, [9; 32], project).is_err());
    assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 8, [9; 32], project).is_err());
    assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [8; 32], project).is_err());
    let projection = project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [9; 32], project).unwrap();
    let (slot, fields) = projection.get(0).unwrap();
    assert_eq!((slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset), ("members", "child", "artifact", "s.test.member", "v1", "all"));
    drop(projection);
    assert!(registry.publish_authority(7, [10; 32]));
    assert!(project_child_read(&read, read.belongs_to(&registry), current.as_ref(), 7, [9; 32], project).is_err());
    drop(read.into_erased().into_typed::<Parent>(&registry).ok().unwrap());
    assert!(registry.terminal_is_empty());
}
