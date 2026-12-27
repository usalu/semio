//! 🔀️ A block kind's geometry in and out of files: the first representation with a mesh is what a mesh file shows, a glTF or GLB
//! file becomes one more representation whose url carries the mesh, and the 3d and 5d editors share the download, the file picker,
//! the format choice and the notices. The 2d editor shares the file plumbing.

use semio_framework::kernel::Effect;
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_plugin::Fault;
use semio_s_plugin_block::BlockRepresentation;
use semio_s_plugin_puzzle_assembly::delivery::{download, mesh_bytes, part_name};
pub use semio_s_plugin_puzzle_assembly::{AssemblyFormat, Exported};
use semio_s_plugin_puzzle_assembly::{export_assembly, import_mesh_part, import_part, Piece};
pub use semio_s_plugin_puzzle_assembly::delivery::{language, upload, Upload};
pub use semio_s_plugin_puzzle_assembly::{Language, Loss, LossKind};

/// 📁️ What the file picker and a drop take.
pub const IMPORT_EXTENSIONS: [&str; 8] = [".json", ".zip", ".txt", ".glb", ".gltf", ".obj", ".stl", ".ply"];
/// 📏️ The largest file an import takes.
pub const IMPORT_FILE_BYTES: usize = 4 * 1024 * 1024;
/// 🧮️ That file as a base64 `data:` URL.
pub const IMPORT_PAYLOAD_BYTES: usize = IMPORT_FILE_BYTES.div_ceil(3) * 4 + 256;
/// 🎒️ Raw wire bytes of one import command: the payload, its name and the envelope.
pub const IMPORT_RAW_BYTES: usize = IMPORT_PAYLOAD_BYTES + 4096;
/// 📤️ The largest file one export streams.
pub const EXPORT_BYTES: usize = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES;

/// 🗂️ The formats a block export offers, in the order shown.
pub const EXPORT_FORMATS: [&str; 9] = ["json", "zip", "txt", "glb", "gltf", "obj", "stl", "ply", "png"];

/// 🧲️ What a block kind calls its connection templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Templates {
    Vortices,
    Grips,
}

/// 🥇️ The representation a mesh file shows: the first one with a mesh url, else the first one.
pub fn exported_representation(representations: &[BlockRepresentation]) -> Option<&BlockRepresentation> {
    representations.iter().find(|representation| representation.mesh_url.as_deref().is_some_and(|url| !url.is_empty())).or_else(|| representations.first())
}

/// 📤️ The exported representation as one mesh or picture file, one node at the origin.
pub fn export_representation(representations: &[BlockRepresentation], format: AssemblyFormat) -> Result<Exported, String> {
    let representation = exported_representation(representations).ok_or("the block has no representation")?;
    let bytes = representation.mesh_url.as_deref().and_then(mesh_bytes);
    let name = if representation.name.is_empty() { &representation.id } else { &representation.name };
    let piece = Piece { name: name.clone(), geometry: bytes.as_deref(), translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };
    export_assembly(&[piece], format)
}

/// 📏️ The longest mesh url one representation edit may carry: the store admits one edit of at most 1 MiB.
pub const PART_URL_BYTES: usize = 1_000_000;

/// 📥️ One glTF or GLB file as a new representation with an id none of `existing` holds.
pub fn part_representation(file_name: &str, bytes: &[u8], existing: &[&str]) -> Result<BlockRepresentation, Refusal> {
    let extension = file_name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    let mesh_url = match AssemblyFormat::from_extension(extension) {
        Some(format @ (AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) => import_mesh_part(bytes, format),
        _ => import_part(bytes),
    }.map_err(|_| Refusal::Unreadable)?;
    if mesh_url.len() > PART_URL_BYTES {
        return Err(Refusal::PartTooLarge);
    }
    let id = (1..).map(|number| format!("representation-{number}")).find(|id| !existing.contains(&id.as_str())).unwrap_or_default();
    Ok(BlockRepresentation { id, name: part_name(file_name), mesh_url: Some(mesh_url), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() })
}

/// 📣️ One notice naming everything a mesh or picture file does not hold: losses, further representations and templates.
pub fn mesh_notice(losses: &[Loss], representations: usize, templates: usize, kind: Templates, language: Language) -> Option<String> {
    let mut lines: Vec<String> = losses.iter().map(|loss| loss.message(language)).collect();
    let others = representations.saturating_sub(1);
    if others > 0 {
        lines.push(match language {
            Language::En => format!("Only the first representation with a mesh was exported; {others} other representation(s) were not"),
            Language::De => format!("Nur die erste Darstellung mit Netz wurde exportiert; {others} weitere Darstellung(en) fehlen"),
        });
    }
    if templates > 0 {
        lines.push(match (language, kind) {
            (Language::En, Templates::Vortices) => format!("{templates} vortex template(s) are not geometry and were not exported"),
            (Language::De, Templates::Vortices) => format!("{templates} Wirbelvorlage(n) sind keine Geometrie und wurden nicht exportiert"),
            (Language::En, Templates::Grips) => format!("{templates} grip template(s) are not geometry and were not exported"),
            (Language::De, Templates::Grips) => format!("{templates} Griffvorlage(n) sind keine Geometrie und wurden nicht exportiert"),
        });
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// 🏷️ A file name stem from a block kind's name.
pub fn file_stem(name: &str) -> String {
    let stem: String = name.chars().map(|character| if character.is_alphanumeric() || character == '-' || character == '_' { character } else { '-' }).collect();
    let stem = stem.trim_matches('-');
    if stem.is_empty() { "block".to_string() } else { stem.to_string() }
}

/// 🗂️ The format an export call asks for; `json` when it names none.
pub fn requested_format(format: &str) -> String {
    if format.is_empty() { "json".to_string() } else { format.to_ascii_lowercase() }
}

/// 📦️ The media type of one export format.
pub fn media_type(format: &str) -> &'static str {
    match format {
        "json" => "application/json",
        "zip" => "application/zip",
        "txt" => "text/plain",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "dxf" => "image/vnd.dxf",
        "dwg" => "image/vnd.dwg",
        other => AssemblyFormat::from_extension(other).map_or("application/octet-stream", AssemblyFormat::media_type),
    }
}

/// 📬️ How one file leaves the editor.
pub enum Publication {
    Inline(Vec<Effect>),
    Segmented(ArtifactDownloadOutput),
    Refused(String),
}

/// 📤️ One written file as an inline download while it fits one guest block, else as a segmented one.
pub fn publication(filename: String, format: &str, bytes: &[u8], notice: Option<String>) -> Result<Publication, Fault> {
    let media_type = media_type(format);
    let text = std::str::from_utf8(bytes).ok();
    if text.map_or_else(|| bytes.len().div_ceil(3) * 4, str::len) <= semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES {
        let (data, encoding) = match text {
            Some(text) => (text.to_string(), "utf-8"),
            None => (semio_framework_io_base64::base64_standard_encode(bytes), "base64"),
        };
        let mut effects = vec![Effect::DownloadMediaExport { filename, mime_type: media_type.into(), data, encoding: Some(encoding.into()) }];
        effects.extend(notice.map(|message| Effect::Notify { message }));
        return Ok(Publication::Inline(effects));
    }
    if bytes.len() > EXPORT_BYTES {
        return Ok(Publication::Refused(format!("{filename}: {} B > {EXPORT_BYTES} B", bytes.len())));
    }
    download(filename, media_type, bytes, notice).map(Publication::Segmented)
}

/// 🗂️ The file picker that re-dispatches `importSnapshot` with the picked bytes as a `data:` URL.
pub fn open_effect(request: u64, extensions: &[&str]) -> Effect {
    Effect::RequestFileOpen {
        max_file_bytes: Some(IMPORT_FILE_BYTES as u32),
        req: semio_plugin::RequestId(request),
        accept: format!("application/json,{}", extensions.join(",")),
        read_as: Some("dataUrl".into()),
        import_action: "importSnapshot".into(),
        multiple: false,
        args: None,
    }
}

/// 🚫️ Why one import was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    PartTooLarge,
    Unreadable,
}

impl Refusal {
    pub fn message(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::En, Self::TooLarge) => "The file is too large to import (4 MiB at most).",
            (Language::De, Self::TooLarge) => "Die Datei ist zu groß zum Importieren (höchstens 4 MiB).",
            (Language::En, Self::PartTooLarge) => "The mesh is too large for one representation (about 700 kB as GLB at most).",
            (Language::De, Self::PartTooLarge) => "Das Netz ist zu groß für eine Darstellung (als GLB höchstens etwa 700 kB).",
            (Language::En, Self::Unreadable) => "The file could not be read; the document is unchanged.",
            (Language::De, Self::Unreadable) => "Die Datei konnte nicht gelesen werden; das Dokument ist unverändert.",
        }
    }
}

/// 🔓️ The bytes of one opened or dropped file, from a `data:` URL or plain text, within the size limit.
pub fn raw_bytes(payload: &str) -> Result<Vec<u8>, Refusal> {
    if payload.len() > IMPORT_PAYLOAD_BYTES {
        return Err(Refusal::TooLarge);
    }
    let bytes = if let Some(rest) = payload.strip_prefix("data:") {
        let (header, body) = rest.split_once(',').ok_or(Refusal::Unreadable)?;
        if header.ends_with(";base64") {
            semio_framework_io_base64::base64_standard_decode(body.trim()).map_err(|_| Refusal::Unreadable)?
        } else {
            body.as_bytes().to_vec()
        }
    } else {
        payload.as_bytes().to_vec()
    };
    if bytes.len() > IMPORT_FILE_BYTES { return Err(Refusal::TooLarge); }
    Ok(bytes)
}

/// 🔍️ The content of one opened or dropped file, within the size limit.
pub fn opened(name: &str, payload: &str) -> Result<Upload, Refusal> {
    if payload.len() > IMPORT_PAYLOAD_BYTES {
        return Err(Refusal::TooLarge);
    }
    let extension = name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    if matches!(AssemblyFormat::from_extension(extension), Some(AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) {
        return raw_bytes(payload).map(Upload::Part);
    }
    let opened = upload(name, payload).ok_or(Refusal::Unreadable)?;
    let len = match &opened { Upload::Document(text) => text.len(), Upload::Archive(bytes) | Upload::Part(bytes) => bytes.len() };
    if len > IMPORT_FILE_BYTES { return Err(Refusal::TooLarge); }
    Ok(opened)
}

/// 🎛️ The `format` argument of the export command, shared by both editors.
pub fn format_arg() -> semio_plugin::ActionArgDef {
    let label = semio_ui_locale::LocalizedLabel::native;
    let option = |value: &str, en: &str, de: &str| semio_plugin::ActionArgOption::new(value, label(en, de));
    semio_plugin::ActionArgDef::select("format", label("Format", "Format"), vec![
        option("json", "JSON — the whole block", "JSON – der gesamte Block"),
        option("zip", "ZIP — the whole block as an archive", "ZIP – der gesamte Block als Archiv"),
        option("txt", "Text — the whole block", "Text – der gesamte Block"),
        option("glb", "GLB — first representation as a 3D model", "GLB – erste Darstellung als 3D-Modell"),
        option("gltf", "glTF — first representation as a 3D model", "glTF – erste Darstellung als 3D-Modell"),
        option("obj", "OBJ — surfaces of the first representation, no materials", "OBJ – Flächen der ersten Darstellung, ohne Materialien"),
        option("stl", "STL — surfaces of the first representation, no materials", "STL – Flächen der ersten Darstellung, ohne Materialien"),
        option("ply", "PLY — surfaces of the first representation, no materials", "PLY – Flächen der ersten Darstellung, ohne Materialien"),
        option("png", "PNG — a picture of the first representation", "PNG – ein Bild der ersten Darstellung"),
    ])
    .default_value(&"json")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
