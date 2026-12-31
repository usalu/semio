//! 🪆️ Exact validated linked mesh geometry retained independently of its source snapshot.

use super::LinkedMeshSlot;
use semio_framework_artifact_reference::ArtifactRef;
use semio_plugin::ChildContentView;
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{resolve_mesh_snapshot, ContainerShape3d, Nest3dSnapshot, SemioMeshSnapshot, Shape3d};
use std::collections::{btree_map::Entry, BTreeMap};
use store::os_store::artifact_child::ArtifactChild;

/// 🕸️ Geometry and source revision of one captured child.
#[derive(Clone)]
pub struct ViewerChildMesh {
    pub revision: [u8; 32],
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
}

/// 🔎️ Projects the exact child reference and validates its closed geometry.
pub fn captured_child(children: &ChildContentView, slot: &str, child: &ArtifactChild<SemioMeshSnapshot>) -> Option<ViewerChildMesh> {
    let fields = children.reference_fields(slot, &child.child_id)?;
    let dialect = &child.target.dialect;
    if fields.child_id != child.child_id || fields.artifact_id != child.target.artifact_id || fields.artifact_kind != dialect.artifact_kind || fields.standard != dialect.standard || fields.subset != dialect.subset || dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "mesh" { return None; }
    let revision = children.revision(slot, &child.child_id).ok()?;
    let snapshot = children.typed_read::<SemioMeshSnapshot>(slot, &child.child_id).ok()?;
    let (vertices, triangles) = resolve_mesh_snapshot(&snapshot).ok()?;
    Some(ViewerChildMesh { revision, positions: vertices.into_iter().flatten().collect(), indices: triangles.into_iter().flatten().collect() })
}

type MeshMap = BTreeMap<String, (ArtifactRef, ViewerChildMesh)>;

/// 🧱️ One owned mesh per linked child and slot. The document can rebind without reading or retaining a child Store.
#[derive(Default)]
pub struct CapturedLinkedMeshes {
    parts: MeshMap,
    containers: MeshMap,
}

impl CapturedLinkedMeshes {
    /// 📥️ Captures and validates each linked child once for the lifetime of a job.
    pub fn capture(document: &Nest3dSnapshot, children: &ChildContentView) -> Self {
        let mut captured = Self::default();
        for part in &document.parts {
            if let Shape3d::MeshChild { child } = &part.shape {
                Self::insert(&mut captured.parts, children, "parts", child);
            }
        }
        for container in &document.containers {
            if let ContainerShape3d::MeshChild { child, .. } = &container.shape {
                Self::insert(&mut captured.containers, children, "containers", child);
            }
        }
        captured
    }

    fn insert(meshes: &mut MeshMap, children: &ChildContentView, slot: &str, child: &ArtifactChild<SemioMeshSnapshot>) {
        if let Entry::Vacant(entry) = meshes.entry(child.child_id.clone()) {
            if let Some(mesh) = captured_child(children, slot, child) {
                entry.insert((child.target.clone(), mesh));
            }
        }
    }

    pub(super) fn get(&self, slot: LinkedMeshSlot, child: &ArtifactChild<SemioMeshSnapshot>) -> Option<&ViewerChildMesh> {
        let meshes = match slot { LinkedMeshSlot::Part => &self.parts, LinkedMeshSlot::Container => &self.containers };
        let (target, mesh) = meshes.get(&child.child_id)?;
        (target == &child.target).then_some(mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captured_geometry_reuses_an_exact_reference_and_refuses_a_retarget() {
        let make = |artifact: &str| {
            semio_framework_pack_json::from_json_str::<ArtifactChild<SemioMeshSnapshot>>(
                &format!(r#"{{"childId":"mesh","target":{{"artifactId":"{artifact}","dialect":{{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}}}}"#),
                semio_framework_pack_json::JsonMemberPolicy::Reject,
            ).unwrap()
        };
        let child = make("original");
        let mut captured = CapturedLinkedMeshes::default();
        captured.parts.insert(child.child_id.clone(), (child.target.clone(), ViewerChildMesh {
            revision: [4; 32],
            positions: vec![0.0, 0.0, 0.0, 1.25, 0.0, 0.0, 0.0, 1.5, 0.0],
            indices: vec![0, 1, 2],
        }));
        let geometry = captured.get(LinkedMeshSlot::Part, &child).unwrap();
        assert!(std::ptr::eq(geometry, captured.get(LinkedMeshSlot::Part, &make("original")).unwrap()));
        assert!(captured.get(LinkedMeshSlot::Part, &make("replacement")).is_none());
        assert!(captured.get(LinkedMeshSlot::Container, &child).is_none());
    }
}
