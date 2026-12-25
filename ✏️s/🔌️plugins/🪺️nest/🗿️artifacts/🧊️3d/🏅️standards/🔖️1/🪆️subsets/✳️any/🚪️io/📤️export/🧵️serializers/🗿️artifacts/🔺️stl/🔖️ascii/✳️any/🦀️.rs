//! 🔺️ nest3d → `s.stdio.stl@ascii`, plus the binary form.

use super::super::mesh_formats::{export_stl_ascii, export_stl_binary, Mesh};
use super::{arranged, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 🧵️ All placed copies welded into one triangle list.
fn scene(document: &Nest3dSnapshot) -> Result<Mesh, ExportError> {
    let mut scene = Mesh::default();
    for item in arranged(document)? {
        let mesh = item.mesh.placed(&item.pose)?;
        let base = u32::try_from(scene.positions.len() / 3).map_err(|_| super::super::mesh_formats::CodecError::TooLarge)?;
        scene.indices.extend(mesh.indices.iter().map(|index| base + index));
        scene.positions.extend(mesh.positions);
    }
    Ok(scene)
}

/// 📤️ Binary STL of the layout.
pub fn serialize(document: &Nest3dSnapshot) -> Result<Vec<u8>, ExportError> {
    Ok(export_stl_binary(&scene(document)?)?)
}

/// 📜️ ASCII STL of the layout.
pub fn serialize_ascii(document: &Nest3dSnapshot) -> Result<String, ExportError> {
    Ok(export_stl_ascii("nest3d", &scene(document)?)?)
}
