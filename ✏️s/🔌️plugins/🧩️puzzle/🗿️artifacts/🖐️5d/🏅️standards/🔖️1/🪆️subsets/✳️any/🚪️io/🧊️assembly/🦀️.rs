//! 🧊️ A 5d puzzle as an assembly: each part is one piece, showing its own 3d mesh url or the first representation of its kind.

use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dPart, Puzzle5dScale};
use crate::Puzzle5dSnapshot;
use semio_s_plugin_puzzle_assembly::delivery::mesh_bytes;
use semio_s_plugin_puzzle_assembly::{export_assembly, import_part, AssemblyFormat, Exported, LossKind, Piece};
use std::borrow::Cow;
use std::collections::HashMap;

/// 🔗️ The mesh url a part shows.
pub fn part_mesh_url<'a>(snapshot: &'a Puzzle5dSnapshot, part: &'a Puzzle5dPart) -> Option<&'a str> {
    snapshot.part_mesh_url(part)
}

/// 📤️ Every part of the document as one file. Target volumes are not geometry.
pub fn export_snapshot_assembly(snapshot: &Puzzle5dSnapshot, format: AssemblyFormat) -> Result<Exported, String> {
    export_snapshot_assembly_with_bytes(snapshot, format, &HashMap::new())
}

/// 📦️ Exports using operation-owned bytes for document references, with packaged geometry as fallback.
pub fn export_snapshot_assembly_with_bytes(snapshot: &Puzzle5dSnapshot, format: AssemblyFormat, provided: &HashMap<String, &[u8]>) -> Result<Exported, String> {
    export_snapshot_assembly_with_source(snapshot, format, |url| provided.get(url).copied())
}

/// 📚️ Writes assembly geometry borrowed from the mounted command's retained source.
pub fn export_snapshot_assembly_with_source<'a>(
    snapshot: &Puzzle5dSnapshot, format: AssemblyFormat, provided: impl Fn(&str) -> Option<&'a [u8]>,
) -> Result<Exported, String> {
    let mut meshes: HashMap<&str, Option<Cow<'_, [u8]>>> = HashMap::new();
    let mut has_required_geometry = false;
    for part in snapshot.parts.iter() {
        let selected = part.part_3d.representation_id.is_some();
        has_required_geometry |= selected;
        match part_mesh_url(snapshot, part) {
            Some(url) => {
                has_required_geometry |= url.starts_with("semio-blob:");
                let bytes = meshes.entry(url).or_insert_with(|| provided(url).map(Cow::Borrowed).or_else(|| mesh_bytes(url)));
                if bytes.is_none() && (selected || url.starts_with("semio-blob:")) { return Err(format!("puzzle5d-export-mesh-unavailable: {url}")); }
            }
            None if selected => return Err(format!("puzzle5d-export-representation-unavailable: {}", part.id)),
            None => {}
        }
    }
    let pieces: Vec<Piece<'_>> = snapshot.parts.iter().map(|part| Piece {
        name: part.part_3d.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| part.id.clone()),
        geometry: part_mesh_url(snapshot, part).and_then(|url| meshes.get(url)?.as_deref()),
        translation: part.part_3d.origin,
        rotation: part.part_3d.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]),
        scale: match &part.part_3d.scale {
            Some(Puzzle5dScale::Uniform(scale)) => [*scale; 3],
            Some(Puzzle5dScale::Vec3(scale)) => *scale,
            None => [1.0; 3],
        },
    }).collect();
    let exported = export_assembly(&pieces, format)?;
    if has_required_geometry && exported.losses.iter().any(|loss| loss.kind == LossKind::UnreadableGeometry) {
        return Err("puzzle5d-export-required-mesh-unreadable".into());
    }
    Ok(exported)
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
