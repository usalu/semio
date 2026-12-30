//! 📤️ Which representations a mesh file holds. The editor decides and names them; the browser host reads each one the way the
//! viewport does and writes the file, so no geometry passes through the guest. A file never holds a stand-in.

use super::{mesh_reference::{byte_file_length, is_stored_mesh}, Language, Loss, LossKind};
use semio_s_plugin_block::BlockRepresentation;
use semio_s_plugin_puzzle_assembly::delivery::MESH_ASSETS;

/// 🏷️ The publication format of a parts list.
pub const MESH_PARTS_FORMAT: &str = "mesh-parts";
/// 🧾️ The media type the host recognizes a parts list by.
pub const MESH_PARTS_MEDIA_TYPE: &str = "application/vnd.semio.mesh-parts+json";
/// 🗂️ The formats the host writes from a parts list.
pub const MESH_FILE_FORMATS: [&str; 6] = ["glb", "gltf", "obj", "stl", "ply", "png"];

/// 👁️ One representation the window shows and where it stands.
pub struct ShownMesh<'a> {
    pub representation: &'a BlockRepresentation,
    pub offset: [f64; 3],
}

/// 🚫️ Why no mesh file is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshRefusal {
    NothingShown,
    Unreadable(Vec<String>),
}

fn name(representation: &BlockRepresentation) -> String {
    if representation.name.is_empty() { representation.id.clone() } else { representation.name.clone() }
}

fn listed(names: &[String]) -> String {
    let mut listed = names.iter().take(3).map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
    if names.len() > 3 { listed.push_str(", …"); }
    listed
}

/// 🔎️ The pieces a written assembly replaced by stand-ins.
pub fn unreadable(losses: &[Loss]) -> Vec<String> {
    losses.iter().filter(|loss| matches!(loss.kind, LossKind::MissingGeometry | LossKind::UnreadableGeometry)).flat_map(|loss| loss.pieces.iter().cloned()).collect()
}

/// 🎯️ The representations a mesh file shows: the selected ones, else the active one, else every shown one with a mesh.
/// `visible` is what the window shows, each at its place; a single representation is written at the origin.
pub fn shown_meshes<'a>(visible: &[(&'a BlockRepresentation, [f64; 3])], selected: &[String], active: Option<&str>) -> Vec<ShownMesh<'a>> {
    let mut chosen: Vec<_> = visible.iter().filter(|(representation, _)| selected.iter().any(|id| id.strip_prefix("surface:") == Some(representation.id.as_str()))).collect();
    if chosen.is_empty() {
        chosen = visible.iter().filter(|(representation, _)| Some(representation.id.as_str()) == active).collect();
    }
    if chosen.is_empty() {
        chosen = visible.iter().filter(|(representation, _)| representation.mesh_url.as_deref().is_some_and(|url| !url.is_empty())).collect();
    }
    let single = chosen.len() == 1;
    chosen.into_iter().map(|&(representation, offset)| ShownMesh { representation, offset: if single { [0.0; 3] } else { offset } }).collect()
}

/// 🔗️ Whether the host can read `url`: a byte file beside the document, a mesh the page publishes, or an inline glTF.
fn readable(url: &str) -> bool {
    if is_stored_mesh(url) { return byte_file_length(url).is_some_and(|length| length > 0); }
    url.starts_with("data:model/gltf") || MESH_ASSETS.iter().any(|(known, _, _, _)| *known == url)
}

fn text(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for character in value.chars() {
        match character {
            '"' | '\\' => { quoted.push('\\'); quoted.push(character); }
            control if control < ' ' => quoted.push_str(&format!("\\u{:04x}", control as u32)),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// 📦️ The parts list of the shown representations: what the host reads, where each stands in the Z-up world, and the format it
/// writes. Refused only when a representation names no geometry the host can read.
pub fn mesh_parts(shown: &[ShownMesh<'_>], format: &str) -> Result<String, MeshRefusal> {
    mesh_parts_at_revision(shown, format, None)
}

pub fn mesh_parts_at_revision(shown: &[ShownMesh<'_>], format: &str, revision: Option<[u8; 32]>) -> Result<String, MeshRefusal> {
    if shown.is_empty() { return Err(MeshRefusal::NothingShown); }
    let url = |mesh: &ShownMesh<'_>| mesh.representation.mesh_url.clone().unwrap_or_default();
    let broken: Vec<String> = shown.iter().filter(|mesh| !readable(&url(mesh)) || (revision.is_none() && is_stored_mesh(&url(mesh)))).map(|mesh| name(mesh.representation)).collect();
    if !broken.is_empty() { return Err(MeshRefusal::Unreadable(broken)); }
    let parts: Vec<String> = shown.iter().map(|mesh| {
        let [x, y, z] = mesh.offset.map(|axis| if axis.is_finite() { axis } else { 0.0 });
        format!("{{\"name\":{},\"url\":{},\"translation\":[{x},{y},{z}],\"rotation\":[0,0,0,1],\"scale\":[1,1,1]}}", text(&name(mesh.representation)), text(&url(mesh)))
    }).collect();
    let revision = revision.map(|value| format!(",\"revision\":\"{}\"", value.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).unwrap_or_default();
    Ok(format!("{{\"version\":1{revision},\"format\":{},\"parts\":[{}]}}", text(format), parts.join(",")))
}

impl MeshRefusal {
    /// 🏷️ What a view without a supported language is told.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NothingShown => "block.export.no-mesh-shown",
            Self::Unreadable(_) => "block.export.mesh-unreadable",
        }
    }

    pub fn message(&self, language: Language) -> String {
        match (language, self) {
            (Language::En, Self::NothingShown) => "Nothing was exported: no shown representation has a mesh.".into(),
            (Language::De, Self::NothingShown) => "Nichts wurde exportiert: Keine angezeigte Darstellung hat ein Netz.".into(),
            (Language::En, Self::Unreadable(names)) => format!("Nothing was exported: the geometry of {} is missing or unreadable.", listed(names)),
            (Language::De, Self::Unreadable(names)) => format!("Nichts wurde exportiert: Die Geometrie von {} fehlt oder ist unlesbar.", listed(names)),
        }
    }
}
