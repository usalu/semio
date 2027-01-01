//! 🔀️ A block kind's geometry in and out of files: a mesh file holds the representations the editor shows, a glTF or GLB
//! file becomes one more representation whose url carries the mesh, and the 3d and 5d editors share the download, the file picker,
//! the format choice and the notices. The 2d editor shares the file plumbing.

#[cfg(feature = "brep_source")]
#[path = "📤️brep-source/🦀️.rs"]
pub mod brep_source_export;

#[path = "🧊️brep-data-url/🦀️.rs"]
mod brep_data_url;
pub use brep_data_url::BrepDataUrl;

#[path = "📂️brep-picker/🦀️.rs"]
mod brep_picker;
pub use brep_picker::issue_brep_picker;

use semio_framework::kernel::Effect;
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_plugin::{Fault, FaultOrigin};
use semio_s_plugin_block::BlockRepresentation;
use semio_s_plugin_puzzle_assembly::delivery::{classify_upload, download, mesh_bytes, part_name};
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
/// 🧊️ What the mesh picker and a mesh drop take.
pub const MESH_EXTENSIONS: [&str; 5] = [".glb", ".gltf", ".obj", ".stl", ".ply"];
/// 🗃️ What the block file picker and a block file drop take.
pub const DOCUMENT_EXTENSIONS: [&str; 3] = [".json", ".zip", ".txt"];
/// 🐘️ The largest mesh file a mesh import takes, and the largest GLB it keeps beside the document.
pub const MESH_FILE_BYTES: usize = 64 * 1024 * 1024;
/// 🪶️ The largest mesh file and GLB that travel inside the document as a `data:` URL.
pub const MESH_INLINE_BYTES: usize = 512 * 1024;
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

/// 📤️ The exported representation as one mesh or picture file, one node at the origin. A representation without readable
/// geometry is refused: a file never holds a stand-in.
pub fn export_representation(representations: &[BlockRepresentation], format: AssemblyFormat) -> Result<Exported, String> {
    let representation = exported_representation(representations).ok_or("the block has no representation")?;
    let bytes = representation.mesh_url.as_deref().and_then(mesh_bytes);
    let name = if representation.name.is_empty() { &representation.id } else { &representation.name };
    let piece = Piece { name: name.clone(), geometry: bytes.as_deref(), translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };
    let exported = export_assembly(&[piece], format)?;
    if !mesh_export::unreadable(&exported.losses).is_empty() {
        return Err(format!("no readable geometry for representation {name}"));
    }
    Ok(exported)
}

/// 📤️ What the editor's mesh export holds, and why it refuses.
#[path = "📤️mesh-export/🦀️.rs"]
pub mod mesh_export;

/// 📏️ The longest mesh url one representation edit may carry: the store admits one edit of at most 1 MiB.
pub const PART_URL_BYTES: usize = 1_000_000;

/// 📥️ One glTF or GLB file as a new representation with an id none of `existing` holds.
pub fn part_representation(file_name: &str, bytes: &[u8], existing: &[&str]) -> Result<BlockRepresentation, Refusal> {
    let extension = file_name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    let mesh_url = if bytes.starts_with(b"glTF") {
        import_part(bytes)
    } else {
        match AssemblyFormat::from_extension(extension) {
            Some(format @ (AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) => import_mesh_part(bytes, format),
            _ => import_part(bytes),
        }
    }.map_err(|error| match error.as_str() {
        "malformed" => Refusal::MeshDamaged,
        message if message.starts_with("external:") => Refusal::MeshNeedsFile,
        _ => Refusal::Unreadable,
    })?;
    if mesh_url.len() > PART_URL_BYTES {
        return Err(Refusal::PartTooLarge);
    }
    Ok(representation_with_url(file_name, mesh_url, existing))
}

fn representation_with_url(file_name: &str, mesh_url: String, existing: &[&str]) -> BlockRepresentation {
    let id = (1..).map(|number| format!("representation-{number}")).find(|id| !existing.contains(&id.as_str())).unwrap_or_default();
    BlockRepresentation { id, name: part_name(file_name), mesh_url: Some(mesh_url), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }
}

/// 🧊️ Preparing checked mesh imports before host publication.
#[path = "🧊️mesh-reference/🦀️.rs"]
pub mod mesh_reference;

/// 📣️ One notice naming everything a mesh or picture file does not hold: losses, further representations and templates.
pub fn mesh_notice(losses: &[Loss], others: usize, templates: usize, kind: Templates, language: Language) -> Option<String> {
    let mut lines: Vec<String> = losses.iter().map(|loss| loss.message(language)).collect();
    if others > 0 {
        lines.push(match language {
            Language::En => format!("{others} other representation(s) were not exported."),
            Language::De => format!("{others} weitere Darstellung(en) wurden nicht exportiert."),
        });
    }
    if templates > 0 {
        lines.push(match (language, kind) {
            (Language::En, Templates::Vortices) => format!("{templates} vortex template(s) are not geometry and were not exported."),
            (Language::De, Templates::Vortices) => format!("{templates} Wirbelvorlage(n) sind keine Geometrie und wurden nicht exportiert."),
            (Language::En, Templates::Grips) => format!("{templates} grip template(s) are not geometry and were not exported."),
            (Language::De, Templates::Grips) => format!("{templates} Griffvorlage(n) sind keine Geometrie und wurden nicht exportiert."),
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

/// 📏️ Stable refusal and localized words for the retained Puzzle archive limit.
pub const PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE: (&str, &str, &str) = (
    "catalog-archive-budget-exceeded",
    "The Puzzle catalog exceeds the 65 MiB ZIP export limit.",
    "Der Puzzle-Katalog überschreitet die ZIP-Exportgrenze von 65 MiB.",
);

/// 🚨️ Preserves the archive limit as a declared application refusal on the retained command wire.
pub fn puzzle_catalog_export_fault(error: &'static str) -> Fault {
    if error == PUZZLE_CATALOG_ARCHIVE_LIMIT_NOTICE.0 {
        return Fault::new(FaultOrigin::App, error, error);
    }
    Fault::from(error)
}

/// 🏷️ A portable catalog filename bounded in UTF-8 bytes including its suffix.
pub fn retained_catalog_filename(name: &str) -> String {
    const SUFFIX: &str = ".puzzle-catalog.zip";
    let mut stem = String::new();
    for character in name.chars() {
        let safe = if character.is_alphanumeric() || character == '-' || character == '_' { character } else { '-' };
        if stem.len() + safe.len_utf8() > 255 - SUFFIX.len() { break; }
        stem.push(safe);
    }
    let stem = stem.trim_matches('-');
    let stem = if stem.is_empty() { "block" } else { stem };
    let upper = stem.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9");
    format!("{}{stem}{SUFFIX}", if reserved { "_" } else { "" })
}

const RETAINED_ZIP_INLINE_PLAN_BYTES: usize = 255 * 1024;
const RETAINED_ZIP_PAGED_PLAN_BYTES: usize = 5 * 1024 * 1024;
const RETAINED_ZIP_PLAN_MEDIA_TYPE: &str = "application/vnd.semio.retained-zip-plan+json";

/// 🧳️ Publishes a bounded catalog plan through the guest block or the normal segmented download owner.
pub fn retained_catalog_publication(name: &str, plan: &semio_framework_pack_json::Value) -> Result<Publication, Fault> {
    let length = semio_framework_pack_json::bounded_json_len(plan, RETAINED_ZIP_PAGED_PLAN_BYTES)
        .ok_or_else(|| Fault::from("retained-catalog-plan-too-large"))?;
    let filename = retained_catalog_filename(name);
    let data = plan.to_string();
    if length <= RETAINED_ZIP_INLINE_PLAN_BYTES {
        return Ok(Publication::Inline(vec![Effect::DownloadMediaExport {
            filename,
            mime_type: "application/zip".into(),
            data,
            encoding: Some("retained-zip-v1".into()),
        }]));
    }
    download(filename, RETAINED_ZIP_PLAN_MEDIA_TYPE, data.as_bytes(), None).map(Publication::Segmented)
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
        mesh_export::MESH_PARTS_FORMAT => mesh_export::MESH_PARTS_MEDIA_TYPE,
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

/// 🟰️ The answer to an imported file that equals the open document: the shell says so, nothing changes.
pub fn identical_import_effect() -> Effect {
    Effect::PublishEvent { topic: "shell.import.identical".to_string(), payload: Vec::new() }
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

/// 🧊️ The mesh picker that answers with `importMesh`: the host converts to GLB and keeps a large one beside the document.
pub fn mesh_open_effect(request: u64) -> Effect {
    Effect::RequestFileOpen {
        max_file_bytes: Some(MESH_FILE_BYTES as u32),
        req: semio_plugin::RequestId(request),
        accept: MESH_EXTENSIONS.join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importMesh".into(),
        multiple: false,
        args: None,
    }
}

/// 🚫️ Why one import was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    PartTooLarge,
    InvalidCatalogReference,
    Unreadable,
    MeshUnsupported,
    MeshDamaged,
    MeshNeedsFile,
    MeshEmpty,
    MeshTooLarge,
}

impl Refusal {
    pub fn message(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::En, Self::TooLarge) => "The file is too large to import (4 MiB at most).",
            (Language::De, Self::TooLarge) => "Die Datei ist zu groß zum Importieren (höchstens 4 MiB).",
            (Language::En, Self::PartTooLarge) => "The mesh is too large for one representation (about 750 kB as GLB at most).",
            (Language::De, Self::PartTooLarge) => "Das Netz ist zu groß für eine Darstellung (als GLB höchstens etwa 750 kB).",
            (Language::En, Self::InvalidCatalogReference) => "Use a Block 3D file whose catalog reference matches its vortex kinds.",
            (Language::De, Self::InvalidCatalogReference) => "Verwende eine 3D-Block-Datei, deren Katalogreferenz zu ihren Wirbelarten passt.",
            (Language::En, Self::Unreadable) => "The file could not be read; the document is unchanged.",
            (Language::De, Self::Unreadable) => "Die Datei konnte nicht gelesen werden; das Dokument ist unverändert.",
            (Language::En, Self::MeshUnsupported) => "This is not a mesh the editor reads. Use GLB, glTF, OBJ, STL or PLY.",
            (Language::De, Self::MeshUnsupported) => "Dieses Netz kann der Editor nicht lesen. Verwende GLB, glTF, OBJ, STL oder PLY.",
            (Language::En, Self::MeshDamaged) => "The mesh file is damaged or incomplete; the document is unchanged.",
            (Language::De, Self::MeshDamaged) => "Die Netzdatei ist beschädigt oder unvollständig; das Dokument ist unverändert.",
            (Language::En, Self::MeshNeedsFile) => "The mesh needs further files. Export it as one .glb, or as a .gltf with embedded data.",
            (Language::De, Self::MeshNeedsFile) => "Das Netz benötigt weitere Dateien. Exportiere es als einzelne .glb oder als .gltf mit eingebetteten Daten.",
            (Language::En, Self::MeshEmpty) => "The file contains no surfaces or lines.",
            (Language::De, Self::MeshEmpty) => "Die Datei enthält weder Flächen noch Linien.",
            (Language::En, Self::MeshTooLarge) => "The mesh is larger than 64 MiB. Reduce its triangles and import it again.",
            (Language::De, Self::MeshTooLarge) => "Das Netz ist größer als 64 MiB. Verringere die Dreiecke und importiere es erneut.",
        }
    }
}

#[path = "🗂️file-base64/🦀️.rs"]
pub mod file_base64;
pub use file_base64::FileBase64;

/// 🔓️ The bytes of one opened or dropped file, from a `data:` URL or plain text, within the size limit.
pub fn raw_bytes(payload: &str) -> Result<Vec<u8>, Refusal> {
    if let Some(file) = FileBase64::from_payload(payload)? { return file.decode(); }
    let bytes = if let Some(rest) = payload.strip_prefix("data:") {
        rest.split_once(',').ok_or(Refusal::Unreadable)?.1.as_bytes().to_vec()
    } else {
        payload.as_bytes().to_vec()
    };
    if bytes.len() > IMPORT_FILE_BYTES { return Err(Refusal::TooLarge); }
    Ok(bytes)
}

/// 🔍️ The content of one opened or dropped file, within the size limit.
pub fn opened(name: &str, payload: &str) -> Result<Upload, Refusal> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    if matches!(AssemblyFormat::from_extension(extension), Some(AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) {
        return raw_bytes(payload).map(Upload::Part);
    }
    let opened = match FileBase64::from_payload(payload)? {
        Some(file) => classify_upload(name, file.decode()?),
        None => upload(name, payload),
    }.ok_or(Refusal::Unreadable)?;
    let len = match &opened { Upload::Document(text) => text.len(), Upload::Archive(bytes) | Upload::Part(bytes) => bytes.len() };
    if len > IMPORT_FILE_BYTES { return Err(Refusal::TooLarge); }
    Ok(opened)
}

const PUZZLE_CATALOG_FORMAT: (&str, &str, &str) = ("puzzle-catalog", "Puzzle catalog", "Puzzle-Katalog");

/// 🎛️ The shared Block representation export formats.
pub fn format_arg() -> semio_plugin::ActionArgDef {
    representation_format_arg(&[])
}

/// 🧊️ Offers exact Semio BRep and Puzzle catalog export on the Block3D editor.
pub fn brep_format_arg() -> semio_plugin::ActionArgDef {
    representation_format_arg(&[
        ("sbrep", "Semio BRep — exact original source", "Semio-BRep – exakte Originalquelle"),
        PUZZLE_CATALOG_FORMAT,
    ])
}

/// 🧩️ Offers exact Puzzle geometry export on the Block5D editor.
pub fn puzzle_format_arg() -> semio_plugin::ActionArgDef {
    representation_format_arg(&[PUZZLE_CATALOG_FORMAT])
}

fn representation_format_arg(extra: &[(&str, &str, &str)]) -> semio_plugin::ActionArgDef {
    let label = semio_ui_locale::LocalizedLabel::native;
    let option = |value: &str, en: &str, de: &str| semio_plugin::ActionArgOption::new(value, label(en, de));
    let mut formats = vec![
        option("json", "JSON — the whole block", "JSON – der gesamte Block"),
        option("zip", "ZIP — the whole block as an archive", "ZIP – der gesamte Block als Archiv"),
        option("txt", "Text — the whole block", "Text – der gesamte Block"),
        option("glb", "GLB — the shown representations as a 3D model", "GLB – die angezeigten Darstellungen als 3D-Modell"),
        option("gltf", "glTF — the shown representations as a 3D model", "glTF – die angezeigten Darstellungen als 3D-Modell"),
        option("obj", "OBJ — surfaces of the shown representations, no materials", "OBJ – Flächen der angezeigten Darstellungen, ohne Materialien"),
        option("stl", "STL — surfaces of the shown representations, no materials", "STL – Flächen der angezeigten Darstellungen, ohne Materialien"),
        option("ply", "PLY — surfaces of the shown representations, no materials", "PLY – Flächen der angezeigten Darstellungen, ohne Materialien"),
        option("png", "PNG — a picture of the shown representations", "PNG – ein Bild der angezeigten Darstellungen"),
    ];
    formats.extend(extra.iter().map(|&(value, en, de)| option(value, en, de)));
    semio_plugin::ActionArgDef::select("format", label("Format", "Format"), formats).default_value(&"json")
}


/// \u{1f4cf}\uFE0F The first derived BRep preview profile accepts at most this many GLB bytes.
pub const DERIVED_GLB_MAXIMUM_BYTES: usize = 8192;
/// \u{1f4ce}\uFE0F The same binary glTF data URL prefix used by mesh publication.
pub const DERIVED_GLB_DATA_URL_PREFIX: &str = "data:model/gltf-binary;base64,";

pub use semio_framework_io_base64::Base64EncodeGrant;

/// \u{1f9f5}\uFE0F Retained base64 encoding of a completed, bounded derived GLB.
pub struct DerivedGlbEncoding {
    cursor: semio_framework_io_base64::Base64EncodeCursor,
}

impl DerivedGlbEncoding {
    /// \u{1f331}\uFE0F Takes the completed GLB bytes without copying; refusal returns the original owner.
    pub fn new(input: Vec<u8>) -> Result<Self, Vec<u8>> {
        if input.len() < 12 || input.len() > DERIVED_GLB_MAXIMUM_BYTES || &input[..4] != b"glTF"
            || u32::from_le_bytes([input[4], input[5], input[6], input[7]]) != 2
            || u32::from_le_bytes([input[8], input[9], input[10], input[11]]) as usize != input.len() {
            return Err(input);
        }
        match semio_framework_io_base64::Base64EncodeCursor::new_prefixed(input, DERIVED_GLB_DATA_URL_PREFIX, PART_URL_BYTES) {
            Ok(cursor) => Ok(Self { cursor }),
            Err((_, input)) => Err(input),
        }
    }
    /// \u{1f4d0}\uFE0F Bytes of output backing required before the next turn can allocate.
    pub fn capacity_demand(&self) -> usize { self.cursor.next_capacity_byte_demand() }
    /// \u23ED\uFE0F Encodes only work, copy and capacity admitted by the caller.
    pub fn advance(&mut self, grant: semio_framework_io_base64::Base64EncodeGrant) -> Result<semio_framework_io_base64::Base64EncodeReceipt, semio_framework_io_base64::Base64ControlError> { self.cursor.advance(grant) }
    /// \u{1f9fe}\uFE0F Observes any allocation and work retained by the last turn, including a failed turn.
    pub fn last_receipt(&self) -> semio_framework_io_base64::Base64EncodeReceipt { self.cursor.last_receipt() }
    /// ✅️ Whether the complete data URL can transfer to the representation.
    pub fn ready(&self) -> bool { self.cursor.complete() }
    /// \u{1f4ca}\uFE0F Number of input bytes already consumed.
    pub fn consumed(&self) -> usize { self.cursor.consumed() }
    /// \u{1f6d1}\uFE0F Withholds partial output while preserving both owned buffers for retirement.
    pub fn cancel(&mut self) { self.cursor.cancel(); }
    /// \u{1f4e4}\uFE0F Transfers the complete prefixed data URL bytes once.
    pub fn take_encoded(&mut self) -> Option<String> { self.cursor.take_text() }
    /// \u267B\uFE0F Returns both remaining buffer owners to the caller for paid retirement.
    pub fn withdraw(self) -> semio_framework_io_base64::Base64EncodeParts { self.cursor.withdraw() }
}

/// \u{1f9f5}\uFE0F Retained canonical base64 encoding of a separately owned bounded source Pack.
pub struct OriginalBrepEncoding { cursor: semio_framework_io_base64::Base64EncodeCursor }

impl OriginalBrepEncoding {
    /// \u{1f331}\uFE0F Admits exact source bytes without copying; refusal returns their original owner.
    pub fn new(input: Vec<u8>) -> Result<Self, Vec<u8>> {
        if input.is_empty() || input.len() > 4096 { return Err(input); }
        match semio_framework_io_base64::Base64EncodeCursor::new(input, 5464) {
            Ok(cursor) => Ok(Self { cursor }),
            Err((_, input)) => Err(input),
        }
    }
    /// \u{1f4d0}\uFE0F Bytes of output backing required before the next turn can allocate.
    pub fn capacity_demand(&self) -> usize { self.cursor.next_capacity_byte_demand() }
    /// \u23ED\uFE0F Encodes only work, copy and capacity admitted by the caller.
    pub fn advance(&mut self, grant: semio_framework_io_base64::Base64EncodeGrant) -> Result<semio_framework_io_base64::Base64EncodeReceipt, semio_framework_io_base64::Base64ControlError> { self.cursor.advance(grant) }
    /// \u{1f9fe}\uFE0F Observes the actual last-turn allocation and work receipt.
    pub fn last_receipt(&self) -> semio_framework_io_base64::Base64EncodeReceipt { self.cursor.last_receipt() }
    /// \u{1f4ca}\uFE0F Number of source bytes already encoded.
    pub fn consumed(&self) -> usize { self.cursor.consumed() }
    /// \u{1f6d1}\uFE0F Withholds partial output while retaining both buffers.
    pub fn cancel(&mut self) { self.cursor.cancel(); }
    /// \u{1f4e4}\uFE0F Transfers a complete canonical base64 body once.
    pub fn take_encoded(&mut self) -> Option<Vec<u8>> { self.cursor.take_output() }
    /// \u267B\uFE0F Returns both remaining buffer owners for paid retirement.
    pub fn withdraw(self) -> semio_framework_io_base64::Base64EncodeParts { self.cursor.withdraw() }
}

#[cfg(test)]
mod derived_glb_encoding_tests {
    use super::*;
    use semio_framework_io_base64::Base64EncodeGrant;
    fn glb() -> Vec<u8> { b"glTF\x02\0\0\0\x0c\0\0\0".to_vec() }
    #[test]
    fn bounded_derived_glb_encoding_withholds_and_returns_owned_input() {
        let mut work = DerivedGlbEncoding::new(glb()).ok().unwrap();
        let capacity = DERIVED_GLB_DATA_URL_PREFIX.len() + 16;
        assert_eq!(work.capacity_demand(), capacity);
        assert_eq!(work.advance(Base64EncodeGrant::default()).unwrap().work_units, 0);
        assert!(work.take_encoded().is_none());
        let prefix_grant = Base64EncodeGrant { work_units: DERIVED_GLB_DATA_URL_PREFIX.len(), copy_bytes: DERIVED_GLB_DATA_URL_PREFIX.len(), capacity_bytes: capacity };
        assert_eq!(work.advance(prefix_grant).unwrap().copied_bytes, DERIVED_GLB_DATA_URL_PREFIX.len());
        while work.consumed() < 12 { work.advance(Base64EncodeGrant { work_units: 1, copy_bytes: 4, capacity_bytes: capacity }).unwrap(); }
        assert_eq!(work.take_encoded().unwrap(), "data:model/gltf-binary;base64,Z2xURgIAAAAMAAAA");
        assert!(work.take_encoded().is_none());
        assert_eq!(work.withdraw().input, glb());
        let mut cancelled = DerivedGlbEncoding::new(glb()).ok().unwrap();
        cancelled.advance(prefix_grant).unwrap();
        cancelled.cancel();
        assert!(cancelled.take_encoded().is_none());
        assert!(cancelled.advance(Base64EncodeGrant { work_units: 1, copy_bytes: 4, capacity_bytes: capacity }).is_err());
        assert_eq!(cancelled.withdraw().input, glb());
        let mut invalid = glb(); invalid[8] = 16;
        assert!(DerivedGlbEncoding::new(invalid).is_err());
    }

    #[test]
    fn bounded_source_encoding_retains_original_and_cancellation() {
        let input = vec![0, 1, 2, 127, 128, 255];
        let mut work = OriginalBrepEncoding::new(input.clone()).ok().unwrap();
        assert_eq!(work.advance(Base64EncodeGrant::default()).unwrap().work_units, 0);
        assert!(work.take_encoded().is_none());
        while work.consumed() < input.len() { work.advance(Base64EncodeGrant { work_units: 1, copy_bytes: 4, capacity_bytes: 8 }).unwrap(); }
        assert_eq!(work.take_encoded().unwrap(), b"AAECf4D/");
        assert_eq!(work.withdraw().input, input);
        let mut cancelled = OriginalBrepEncoding::new(vec![1, 2, 3]).ok().unwrap();
        cancelled.cancel(); assert!(cancelled.take_encoded().is_none());
        assert_eq!(cancelled.withdraw().input, vec![1, 2, 3]);
        assert!(OriginalBrepEncoding::new(vec![0; 4097]).is_err());
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
