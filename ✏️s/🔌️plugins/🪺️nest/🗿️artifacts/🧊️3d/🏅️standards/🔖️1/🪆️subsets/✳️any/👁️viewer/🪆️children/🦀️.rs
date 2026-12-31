//! 🪆️ Immutable viewer projections of captured mesh children.

use crate::schema::snapshot::{ContainerShape3d, Nest3dSnapshot, SemioMeshSnapshot, Shape3d};
use semio_plugin::ChildContentView;
use crate::scene::{ViewerChildMesh, ViewerChildMeshes};
use store::os_store::artifact_child::ArtifactChild;

/// 🧊️ Returns the captured mesh for one linked artifact.
pub fn viewer_mesh(children: &ChildContentView, slot: &str, child: &ArtifactChild<SemioMeshSnapshot>) -> Option<ViewerChildMesh> {
    crate::problem::children::captured_child(children, slot, child)
}

/// 🎞️ Captures both part and target children for a view.
pub fn capture(document: &Nest3dSnapshot, children: &ChildContentView) -> ViewerChildMeshes {
    capture_for(document, children, true, true)
}

/// 🔎️ Captures the requested child slots for a view.
pub fn capture_for(document: &Nest3dSnapshot, children: &ChildContentView, parts: bool, targets: bool) -> ViewerChildMeshes {
    let mut result = ViewerChildMeshes::default();
    if parts {
        for part in &document.parts {
            if let Shape3d::MeshChild { child } = &part.shape {
                if let Some(mesh) = viewer_mesh(children, "parts", child) { result.parts.insert(part.id.clone(), mesh); }
            }
        }
    }
    if targets {
        for container in &document.containers {
            if let ContainerShape3d::MeshChild { child, .. } = &container.shape {
                if let Some(mesh) = viewer_mesh(children, "containers", child) { result.containers.insert(container.id.clone(), mesh); }
            }
        }
    }
    result
}
