//! 🖨️ nest3d → 3MF: one mesh resource per part, one build item per placed copy.

use super::super::mesh_formats::{export_3mf, Item3mf, Part3mf};
use super::{arranged, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 📤️ 3MF package of the layout.
pub fn serialize(document: &Nest3dSnapshot) -> Result<Vec<u8>, ExportError> {
    let scene = arranged(document)?;
    let mut resources: Vec<(&str, &super::super::mesh_formats::Mesh)> = Vec::new();
    let items: Vec<Item3mf> = scene
        .iter()
        .map(|item| {
            let part = resources.iter().position(|(id, _)| *id == item.part_id).unwrap_or_else(|| {
                resources.push((item.part_id, &item.mesh));
                resources.len() - 1
            });
            Item3mf { part, pose: item.pose }
        })
        .collect();
    Ok(export_3mf(&resources.iter().map(|(name, mesh)| Part3mf { name, mesh }).collect::<Vec<_>>(), &items)?)
}
