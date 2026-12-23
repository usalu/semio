//! 🧊️ A 5d puzzle as an assembly: each part is one piece, showing its own 3d mesh url or the first representation of its kind.

use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dPart, Puzzle5dScale};
use crate::Puzzle5dSnapshot;
use semio_s_plugin_puzzle_assembly::delivery::mesh_bytes;
use semio_s_plugin_puzzle_assembly::{export_assembly, import_part, AssemblyFormat, Exported, Piece};
use std::borrow::Cow;
use std::collections::HashMap;

/// 🔗️ The mesh url a part shows.
pub fn part_mesh_url<'a>(snapshot: &'a Puzzle5dSnapshot, part: &'a Puzzle5dPart) -> Option<&'a str> {
    let own = part.part_3d.mesh_url.as_deref().filter(|url| !url.is_empty());
    own.or_else(|| {
        let kind = part.part_kind.as_deref()?;
        let entry = snapshot.kind_catalogs_extra.as_ref()?.parts.iter().find(|entry| entry.id == kind)?;
        entry.representations.iter().map(|representation| representation.url.as_str()).find(|url| !url.is_empty())
    })
}

/// 📤️ Every part of the document as one file. Target volumes are not geometry.
pub fn export_snapshot_assembly(snapshot: &Puzzle5dSnapshot, format: AssemblyFormat) -> Result<Exported, String> {
    let mut meshes: HashMap<&str, Option<Cow<'static, [u8]>>> = HashMap::new();
    for part in snapshot.parts.iter() {
        if let Some(url) = part_mesh_url(snapshot, part) {
            meshes.entry(url).or_insert_with(|| mesh_bytes(url));
        }
    }
    let pieces: Vec<Piece<'_>> = snapshot
        .parts
        .iter()
        .map(|part| Piece {
            name: part.part_3d.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| part.id.clone()),
            geometry: part_mesh_url(snapshot, part).and_then(|url| meshes.get(url)?.as_deref()),
            translation: part.part_3d.origin,
            rotation: part.part_3d.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]),
            scale: match &part.part_3d.scale {
                Some(Puzzle5dScale::Uniform(scale)) => [*scale; 3],
                Some(Puzzle5dScale::Vec3(scale)) => *scale,
                None => [1.0; 3],
            },
        })
        .collect();
    export_assembly(&pieces, format)
}

/// 📥️ One glTF or GLB file as a new part with an id none of `existing` holds.
pub fn part_object(name: &str, bytes: &[u8], existing: &[&str]) -> Result<Puzzle5dPart, String> {
    let mesh_url = import_part(bytes)?;
    let id = std::iter::once(name.to_string()).chain((2..).map(|number| format!("{name}-{number}"))).find(|id| !existing.contains(&id.as_str())).unwrap_or_default();
    let mut part = Puzzle5dPart { id, ..Puzzle5dPart::default() };
    part.part_3d.label = Some(name.to_string());
    part.part_3d.mesh_url = Some(mesh_url);
    part.part_2d.text = Some(name.to_string());
    Ok(part)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
