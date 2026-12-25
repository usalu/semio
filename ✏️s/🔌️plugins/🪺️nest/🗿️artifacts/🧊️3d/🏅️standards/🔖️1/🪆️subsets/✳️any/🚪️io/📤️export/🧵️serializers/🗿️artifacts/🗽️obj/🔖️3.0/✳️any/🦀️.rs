//! 🗽️ nest3d → `s.stdio.obj@3.0`, one object per placed copy.

use super::super::mesh_formats::export_obj;
use super::{arranged, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 📤️ OBJ of the layout; objects are named `part:copy@container:copy`.
pub fn serialize(document: &Nest3dSnapshot) -> Result<String, ExportError> {
    let meshes = arranged(document)?.into_iter().map(|item| Ok((item.name, item.mesh.placed(&item.pose)?))).collect::<Result<Vec<_>, ExportError>>()?;
    Ok(export_obj(&meshes.iter().map(|(name, mesh)| (name.as_str(), mesh)).collect::<Vec<_>>())?)
}
