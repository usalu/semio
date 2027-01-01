//! 🕸️ Linked tetrahedron target backed by an editable Semio mesh child.

use crate::schema::snapshot::{ContainerShape3d, Nest3dSnapshot, SemioMeshSnapshot};
use pack::snapshot::ArtifactPack;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_value::ValueError;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "linked-mesh";
pub const SLOT: &str = "containers";
pub const CHILD_ID: &str = "linked-tetrahedron";
pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🗣️.dsl.semio");
pub const MESH_JSON: &str = include_str!("🖼️assets/🔣️mesh.json");

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Linked Mesh", "Verknüpftes Netz")
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, "box")
}

/// 🧊️ The authored nesting document and its stable mesh reference.
pub fn linked_mesh_example() -> Nest3dSnapshot {
    crate::io::text::snapshot::parse_dsl(PRIMARY_TEXT).expect("linked mesh example parses")
}

/// 🔗️ Genesis only for the example’s declared typed child.
pub fn genesis_child_pack(snapshot: &Nest3dSnapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, ValueError> {
    if slot != SLOT || child_id != CHILD_ID { return Ok(None); }
    let matches = snapshot.containers.iter().any(|row| row.id == "tetrahedron" && match &row.shape {
        ContainerShape3d::MeshChild { child, .. } => child.child_id == CHILD_ID && child.target.artifact_id == CHILD_ID && child.target.dialect.artifact_kind == "s.stdio.semio" && child.target.dialect.standard == "v1" && child.target.dialect.subset == "mesh",
        _ => false,
    });
    if !matches { return Ok(None); }
    let mesh: SemioMeshSnapshot = from_json_str(MESH_JSON, JsonMemberPolicy::Reject)?;
    Ok(Some(mesh.encode_pack()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
