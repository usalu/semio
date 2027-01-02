//! 🧊️ A 3d puzzle as an assembly: each object is one piece, showing its own mesh url or the first representation of its kind.

use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_artifact_puzzle_3d_model::{Puzzle3dObject, Puzzle3dScale};
use semio_s_plugin_puzzle_assembly::delivery::mesh_bytes;
use semio_s_plugin_puzzle_assembly::{export_assembly, import_part, AssemblyFormat, Exported, Piece};
use std::borrow::Cow;
use std::collections::HashMap;

/// 🔗️ The mesh url an object shows.
pub fn object_mesh_url<'a>(snapshot: &'a Puzzle3dSnapshot, object: &'a Puzzle3dObject) -> Option<&'a str> {
    let own = object.mesh_url.as_deref().filter(|url| !url.is_empty());
    own.or_else(|| {
        let kind = object.object_kind.as_deref()?;
        let catalog = snapshot.meta.kind_catalogs.as_ref()?.objects.iter().find(|entry| entry.id == kind)?;
        catalog.representations.iter().map(|representation| representation.url.as_str()).find(|url| !url.is_empty())
    })
}

/// 📤️ Every object of the document as one file. Target volumes and references are not geometry.
pub fn export_snapshot_assembly(snapshot: &Puzzle3dSnapshot, format: AssemblyFormat) -> Result<Exported, String> {
    let mut meshes: HashMap<&str, Option<Cow<'static, [u8]>>> = HashMap::new();
    for object in &snapshot.objects {
        if let Some(url) = object_mesh_url(snapshot, object) {
            meshes.entry(url).or_insert_with(|| mesh_bytes(url));
        }
    }
    let pieces: Vec<Piece<'_>> = snapshot
        .objects
        .iter()
        .map(|object| Piece {
            name: object.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| object.id.clone()),
            geometry: object_mesh_url(snapshot, object).and_then(|url| meshes.get(url)?.as_deref()),
            translation: object.origin,
            rotation: object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]),
            scale: match object.scale {
                Some(Puzzle3dScale::Uniform(scale)) => [scale; 3],
                Some(Puzzle3dScale::Vec3(scale)) => scale,
                None => [1.0; 3],
            },
        })
        .collect();
    export_assembly(&pieces, format)
}

/// 📥️ One glTF or GLB file as a new object with an id none of `existing` holds.
pub fn part_object(name: &str, bytes: &[u8], existing: &[&str]) -> Result<Puzzle3dObject, String> {
    let mesh_url = import_part(bytes)?;
    let id = std::iter::once(name.to_string()).chain((2..).map(|number| format!("{name}-{number}"))).find(|id| !existing.contains(&id.as_str())).unwrap_or_default();
    Ok(Puzzle3dObject { representation_id: None, id, label: Some(name.to_string()), object_kind: None, anchor: Default::default(), origin: [0.0; 3], orientation: None, scale: None, mesh_url: Some(mesh_url), vortices: Vec::new(), hidden: false, locked: false })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
