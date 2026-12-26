//! 🛡️ CAD import admission: which file formats the import routes accept, how many bytes they accept, how a picked file's pages are read into one buffer in bounded slices, and the typed refusals they answer instead of guessing. See [`super`].

use semio_framework_diagnostic::{Fault, FaultCode, FaultOrigin};
use semio_framework_value::{ByteReadSource, DslValue};

use semio_s_artifact_cad_cad_model::snapshot::{cad_format_of_id, CadPaneId};

use super::{cad_file_bytes_from_payload, cad_file_text_from_payload, CadImportedObject};
use crate::import_objects::CadObjectImport;

//#region 🔖️Limits
/// 📏️ The most bytes one CAD import accepts — the framework's raw original-media ceiling (`RAW_MEDIA_BYTES`), the largest file the paged picker route can lend one guest. The language-agnostic fixture `🧫️fixtures/📥️import-admission` declares the same number and the TypeScript twin reads it from there.
pub const CAD_IMPORT_MAXIMUM_BYTES: usize = semio_plugin::original_media::RAW_MEDIA_BYTES;

/// 🍰️ The file bytes one charged slice of an import covers — one original-media page.
pub const CAD_IMPORT_SLICE_BYTES: usize = 4096;

/// 🔍️ The leading bytes a file's format is recognised from.
pub const CAD_IMPORT_SNIFF_BYTES: usize = 4096;

/// 🧮️ Guest memory one file byte may need while it is read and decoded: the original pages, the contiguous buffer and the decoder's own working set.
pub const CAD_IMPORT_WORKING_SET_FACTOR: usize = 24;

/// 🍰️ How many slices a payload of `bytes` is charged in.
pub fn cad_import_slices(bytes: usize) -> usize {
    bytes.div_ceil(CAD_IMPORT_SLICE_BYTES)
}

/// 🧠️ Whether a guest already holding `resident` bytes can read and decode `bytes` more and stay at or under `refusal_ceiling` — a typed refusal beats an out-of-memory abort.
pub fn cad_import_memory_admits(bytes: usize, resident: usize, refusal_ceiling: usize) -> bool {
    resident.saturating_add(bytes.saturating_mul(CAD_IMPORT_WORKING_SET_FACTOR)) <= refusal_ceiling
}

/// 📐️ The exact byte length of a binary STL holding `triangles` triangles (an 84-byte header and 50 bytes each), `None` where the length overflows: sizes are 64-bit and checked on every target, so no 32-bit `usize` can wrap or panic on a hostile count.
pub fn cad_import_stl_binary_bytes(triangles: u64) -> Option<u64> {
    triangles.checked_mul(50)?.checked_add(84)
}
//#endregion 🔖️Limits

//#region 🔖️Format
/// 🗂️ The file formats the CAD import routes read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadImportFormat {
    Step,
    Ifc,
    Obj,
    Stl,
    Glb,
    Gltf,
    Ply,
    Dxf,
    Scene,
    Dwg,
}

impl CadImportFormat {
    pub const ALL: [CadImportFormat; 10] = [Self::Step, Self::Ifc, Self::Obj, Self::Stl, Self::Glb, Self::Gltf, Self::Ply, Self::Dxf, Self::Scene, Self::Dwg];

    /// 🏷️ The format id fault notices and language-agnostic fixtures name.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::Ifc => "ifc",
            Self::Obj => "obj",
            Self::Stl => "stl",
            Self::Glb => "glb",
            Self::Gltf => "gltf",
            Self::Ply => "ply",
            Self::Dxf => "dxf",
            Self::Scene => "scene",
            Self::Dwg => "dwg",
        }
    }

    /// 🧾️ The `CAD_FORMATS` row this format is read as. A table without it offers the format under no kind and no extension,
    /// so admission refuses such a file as unknown.
    fn row(self) -> Option<&'static semio_s_artifact_cad_cad_model::snapshot::CadFormat> {
        cad_format_of_id(if self == Self::Scene { "json" } else { self.id() }).filter(|row| row.import)
    }

    /// 🚪️ The stdio kind this format is declared under — what Open File offers.
    pub fn stdio_kind(self) -> &'static str {
        self.row().map_or("", |row| row.kind)
    }

    /// 🏷️ The file extensions (lowercase, no dot) this format is read from — the one list the chooser, admission and the language-agnostic fixture share.
    pub fn extensions(self) -> &'static [&'static str] {
        self.row().map_or(&[], |row| row.extensions)
    }

    /// 🔎️ The format a file name's extension declares, ignoring case; `None` for every other extension.
    pub fn of_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let extension = lower.rsplit_once('.')?.1;
        Self::ALL.into_iter().find(|format| format.extensions().contains(&extension))
    }

    /// 🔬️ The format a file's leading bytes declare, `total` being the whole file's length: DWG and GLB by magic, a binary STL by its exact triangle-count size, STEP by its exchange header, PLY by its magic line, glTF text by a JSON opening that names glTF members, a scene by any other JSON opening, an ASCII STL by `solid`, DXF by its opening group and an OBJ by its first statement; `None` for everything else.
    pub fn sniff(head: &[u8], total: usize) -> Option<Self> {
        let head = &head[..head.len().min(CAD_IMPORT_SNIFF_BYTES)];
        if head.starts_with(b"AC10") {
            return Some(Self::Dwg);
        }
        if head.starts_with(b"glTF") {
            return Some(Self::Glb);
        }
        if head.len() >= 84 && total >= 84 {
            let triangles = u64::from(u32::from_le_bytes([head[80], head[81], head[82], head[83]]));
            if cad_import_stl_binary_bytes(triangles).is_some_and(|expected| u64::try_from(total).is_ok_and(|total| total == expected)) {
                return Some(Self::Stl);
            }
        }
        let text = head.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(head);
        let text = &text[text.iter().position(|byte| !byte.is_ascii_whitespace()).unwrap_or(text.len())..];
        if text.starts_with(b"ISO-10303-21") {
            let ifc = text.windows(11).position(|window| window == b"FILE_SCHEMA").is_some_and(|at| text[at..].iter().take(32).copied().collect::<Vec<u8>>().windows(4).any(|window| window == b"'IFC"));
            return Some(if ifc { Self::Ifc } else { Self::Step });
        }
        if text.starts_with(b"ply\n") || text.starts_with(b"ply\r") {
            return Some(Self::Ply);
        }
        if text.starts_with(b"{") || text.starts_with(b"[") {
            let holds = |needle: &[u8]| text.windows(needle.len()).any(|window| window == needle);
            let gltf = !holds(b"spatial.") && [&b"\"asset\""[..], b"\"accessors\"", b"\"bufferViews\""].iter().any(|member| holds(member));
            return Some(if gltf { Self::Gltf } else { Self::Scene });
        }
        if text.len() >= 5 && text[..5].eq_ignore_ascii_case(b"solid") {
            return Some(Self::Stl);
        }
        let mut groups = text.split(|byte| *byte == b'\n').map(<[u8]>::trim_ascii);
        if let (Some(code), Some(value)) = (groups.next(), groups.next()) {
            if (code == b"0" && value == b"SECTION") || code == b"999" {
                return Some(Self::Dxf);
            }
        }
        const OBJ_STATEMENTS: [&[u8]; 12] = [b"v", b"vt", b"vn", b"vp", b"f", b"l", b"p", b"o", b"g", b"s", b"mtllib", b"usemtl"];
        let statement = text.split(|byte| *byte == b'\n').map(<[u8]>::trim_ascii).find(|line| !line.is_empty() && !line.starts_with(b"#"))?;
        let keyword = statement.split(|byte| byte.is_ascii_whitespace()).next()?;
        OBJ_STATEMENTS.contains(&keyword).then_some(Self::Obj)
    }

    /// 📦️ Whether the file adds objects to a pane; a scene replaces the document instead.
    pub const fn is_object(self) -> bool {
        !matches!(self, Self::Scene)
    }
}
//#endregion 🔖️Format

/// 📂️ The `accept` filter the Import CAD File chooser offers: every extension admission reads, dotted, sorted and comma-joined.
pub fn cad_import_accept() -> String {
    let mut extensions: Vec<String> = CadImportFormat::ALL.iter().flat_map(|format| format.extensions().iter().map(|extension| format!(".{extension}"))).collect();
    extensions.sort_unstable();
    extensions.join(",")
}

//#region 🔖️Stall
/// 🐌️ How many turns an import may take without moving its own progress before it ends as [`CadImportRefusal::Stalled`].
pub const CAD_IMPORT_IDLE_TURNS: u32 = 16_384;

/// ⏱️ Counts the turns since an import's progress last moved: progress, never time, decides that it is stuck.
#[derive(Debug, Default)]
pub struct CadImportStallWatch<P> {
    seen: P,
    idle: u32,
}

impl<P: PartialEq> CadImportStallWatch<P> {
    /// 🧮️ Records one turn at `progress`; `true` once [`CAD_IMPORT_IDLE_TURNS`] turns passed without a change.
    pub fn idle(&mut self, progress: P) -> bool {
        if progress == self.seen {
            self.idle = self.idle.saturating_add(1);
        } else {
            self.seen = progress;
            self.idle = 0;
        }
        self.idle >= CAD_IMPORT_IDLE_TURNS
    }
}
//#endregion 🔖️Stall

//#region 🔖️Refusal
/// 🚫️ Why an import route refuses a file, before or while it is read and decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CadImportRefusal {
    Oversize { bytes: usize },
    UnknownFormat,
    Unreadable(CadImportFormat),
    Memory { bytes: usize },
    Truncated { bytes: usize, received: usize },
    Stalled,
}

impl CadImportRefusal {
    pub const OVERSIZE_CODE: &'static str = "cad.import.oversize";
    pub const UNKNOWN_FORMAT_CODE: &'static str = "cad.import.unknown-format";
    pub const UNREADABLE_CODE: &'static str = "cad.import.unreadable";
    pub const MEMORY_CODE: &'static str = "cad.import.memory";
    pub const TRUNCATED_CODE: &'static str = "cad.import.truncated";
    pub const STALLED_CODE: &'static str = "cad.import.stalled";

    /// 🏷️ The fault code whose bilingual notice the editor declares.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Oversize { .. } => Self::OVERSIZE_CODE,
            Self::UnknownFormat => Self::UNKNOWN_FORMAT_CODE,
            Self::Unreadable(_) => Self::UNREADABLE_CODE,
            Self::Memory { .. } => Self::MEMORY_CODE,
            Self::Truncated { .. } => Self::TRUNCATED_CODE,
            Self::Stalled => Self::STALLED_CODE,
        }
    }

    /// 📣️ The typed fault of this refusal, carrying the placeholder values its notice fills.
    pub fn fault(&self) -> Fault {
        let fault = |message: String| Fault::new(FaultOrigin::App, FaultCode::new(self.code()), message);
        match self {
            Self::Oversize { bytes } => fault(format!("a CAD import holds {bytes} bytes; it accepts at most {CAD_IMPORT_MAXIMUM_BYTES}")).with_param("bytes", bytes.to_string()).with_param("maximum", CAD_IMPORT_MAXIMUM_BYTES.to_string()),
            Self::UnknownFormat => fault("the file is not a STEP, IFC, glTF, GLB, OBJ, STL, PLY, DXF, DWG or spatial scene JSON file".to_string()),
            Self::Unreadable(format) => fault(format!("the file cannot be read as {}", format.id())).with_param("format", format.id()),
            Self::Memory { bytes } => fault(format!("a CAD import of {bytes} bytes needs more guest memory than is free")).with_param("bytes", bytes.to_string()),
            Self::Truncated { bytes, received } => fault(format!("the file ended after {received} of {bytes} bytes")).with_param("bytes", bytes.to_string()).with_param("received", received.to_string()),
            Self::Stalled => fault("the import stopped making progress".to_string()),
        }
    }
}

/// ✅️ Admits one file by its name before any byte is decoded: a known extension and a payload within [`CAD_IMPORT_MAXIMUM_BYTES`].
pub fn admit_cad_import(name: &str, payload_bytes: usize) -> Result<CadImportFormat, CadImportRefusal> {
    let format = CadImportFormat::of_name(name).ok_or(CadImportRefusal::UnknownFormat)?;
    if payload_bytes > CAD_IMPORT_MAXIMUM_BYTES {
        return Err(CadImportRefusal::Oversize { bytes: payload_bytes });
    }
    Ok(format)
}

/// ✅️ Admits one picked file by its leading bytes: a non-empty file within [`CAD_IMPORT_MAXIMUM_BYTES`] whose content is a known format.
pub fn admit_cad_import_bytes(head: &[u8], total: usize) -> Result<CadImportFormat, CadImportRefusal> {
    if total > CAD_IMPORT_MAXIMUM_BYTES {
        return Err(CadImportRefusal::Oversize { bytes: total });
    }
    if total == 0 {
        return Err(CadImportRefusal::UnknownFormat);
    }
    CadImportFormat::sniff(head, total).ok_or(CadImportRefusal::UnknownFormat)
}
//#endregion 🔖️Refusal

//#region 🔖️Reader
/// 📖️ One picked file read into one contiguous buffer in bounded slices: admission reserves the whole buffer once (a refused reservation is a typed memory refusal, never an abort), each step then fills at most the slices it is funded for, and the buffer is the file's bytes only when every one arrived.
#[derive(Debug)]
pub struct CadImportReader {
    total: usize,
    bytes: Vec<u8>,
}

impl CadImportReader {
    /// 🚪️ Admits a file of `total` bytes for a guest holding `resident` bytes under `refusal_ceiling`.
    pub fn admit(total: usize, resident: usize, refusal_ceiling: usize) -> Result<Self, CadImportRefusal> {
        if total == 0 {
            return Err(CadImportRefusal::UnknownFormat);
        }
        if total > CAD_IMPORT_MAXIMUM_BYTES {
            return Err(CadImportRefusal::Oversize { bytes: total });
        }
        if !cad_import_memory_admits(total, resident, refusal_ceiling) {
            return Err(CadImportRefusal::Memory { bytes: total });
        }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(total).map_err(|_| CadImportRefusal::Memory { bytes: total })?;
        Ok(Self { total, bytes })
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn received(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_complete(&self) -> bool {
        self.bytes.len() == self.total
    }

    /// 🍰️ Slices read so far.
    pub fn slices_read(&self) -> usize {
        cad_import_slices(self.bytes.len())
    }

    /// 📖️ Reads at most `slices` further slices from `source`; the slices actually read. A source that ends before its declared length is a typed truncation and keeps what it delivered.
    pub fn read(&mut self, source: &dyn ByteReadSource, slices: usize) -> Result<usize, CadImportRefusal> {
        let mut read = 0;
        while read < slices && !self.is_complete() {
            let offset = self.bytes.len();
            let wanted = (self.total - offset).min(CAD_IMPORT_SLICE_BYTES);
            self.bytes.resize(offset + wanted, 0);
            let delivered = source.read_bytes(offset, &mut self.bytes[offset..offset + wanted]);
            if delivered != wanted {
                self.bytes.truncate(offset + delivered);
                return Err(CadImportRefusal::Truncated { bytes: self.total, received: offset + delivered });
            }
            read += 1;
        }
        Ok(read)
    }

    /// 🔬️ The file's format and its bytes, once every byte arrived.
    pub fn finish(self) -> Result<(CadImportFormat, Vec<u8>), CadImportRefusal> {
        if !self.is_complete() {
            return Err(CadImportRefusal::Truncated { bytes: self.total, received: self.bytes.len() });
        }
        let format = admit_cad_import_bytes(&self.bytes[..self.bytes.len().min(CAD_IMPORT_SNIFF_BYTES)], self.total)?;
        Ok((format, self.bytes))
    }
}

/// 🎬️ What one funded turn of an import run answers.
#[derive(Debug, PartialEq, Eq)]
pub enum CadImportStep {
    /// 📖️ The turn admitted or read `units` slices; `received` of `total` bytes have arrived.
    Reading { units: usize, received: usize, total: usize },
    /// 🛑️ The run was cancelled: the buffer is released and no partial file is kept.
    Cancelled,
    /// 🏁️ Every byte arrived: the file's format and its bytes.
    Complete { format: CadImportFormat, bytes: Vec<u8> },
}

/// 🎬️ The staged read of one picked file — the one state machine the paged picker job drives turn by turn: the first turn admits the file (size, memory, buffer), each further turn reads at most its funded slices, a cancelled turn releases everything, and the last turn hands over the format and the bytes.
#[derive(Debug, Default)]
pub struct CadImportRun {
    reader: Option<CadImportReader>,
    cancelled: bool,
    finished: bool,
}

impl CadImportRun {
    /// 🎬️ One turn over `source`: `slices` funded slices, `resident` and `refusal_ceiling` the guest's memory reading, `cancelled` whether the person stopped the import.
    pub fn step(&mut self, source: &dyn ByteReadSource, resident: usize, refusal_ceiling: usize, slices: usize, cancelled: bool) -> Result<CadImportStep, CadImportRefusal> {
        if cancelled || self.cancelled {
            self.cancelled = true;
            self.reader = None;
            return Ok(CadImportStep::Cancelled);
        }
        if self.finished {
            return Ok(CadImportStep::Cancelled);
        }
        let Some(reader) = self.reader.as_mut() else {
            let reader = CadImportReader::admit(source.byte_len(), resident, refusal_ceiling)?;
            let total = reader.total();
            self.reader = Some(reader);
            return Ok(CadImportStep::Reading { units: 1, received: 0, total });
        };
        if !reader.is_complete() {
            let units = reader.read(source, slices)?;
            return Ok(CadImportStep::Reading { units, received: reader.received(), total: reader.total() });
        }
        self.finished = true;
        let (format, bytes) = self.reader.take().expect("a complete reader is held").finish()?;
        Ok(CadImportStep::Complete { format, bytes })
    }
}
//#endregion 🔖️Reader

//#region 🔖️Decode
/// 🧊️ Decodes one admitted object file into its objects, at least one; a payload the format's reader refuses is a typed refusal, never a guess.
pub fn decode_cad_import_objects(format: CadImportFormat, payload: &DslValue) -> Result<Vec<CadImportedObject>, CadImportRefusal> {
    use crate::import::deserializers::artifacts as readers;
    let unreadable = CadImportRefusal::Unreadable(format);
    let text = || cad_file_text_from_payload(payload).ok_or(unreadable.clone());
    let bytes = || cad_file_bytes_from_payload(payload).ok_or(unreadable.clone());
    match format {
        CadImportFormat::Step => readers::step::v_ap214::any::deserialize_objects(&text()?),
        CadImportFormat::Ifc => readers::ifc::v4::any::deserialize_objects(&text()?),
        CadImportFormat::Obj => readers::obj::v3_0::any::deserialize_objects(&text()?),
        CadImportFormat::Stl => readers::stl::v_ascii::any::deserialize_objects(&bytes()?),
        CadImportFormat::Glb => readers::gltf::v2_0::any::deserialize_objects("object-glb", &bytes()?),
        CadImportFormat::Gltf => readers::gltf::v2_0::any::deserialize_objects("object-gltf", &bytes()?),
        CadImportFormat::Ply => readers::ply::v1_0::any::deserialize_objects(&bytes()?),
        CadImportFormat::Dxf => readers::dxf::v_r12::any::deserialize_objects(&bytes()?),
        CadImportFormat::Dwg => readers::dwg::v_ac1024::any::deserialize_objects(&bytes()?),
        CadImportFormat::Scene => None,
    }
    .ok_or(unreadable)
}

/// 🧵️ [`decode_cad_import_objects`] in steps: reads an object file and leaves its parts to be converted one per turn.
pub fn plan_cad_import_objects(format: CadImportFormat, payload: &DslValue) -> Result<CadObjectImport, CadImportRefusal> {
    use crate::import_objects::{gltf_plan, ifc_plan, mesh_file_plan, obj_plan, step_plan, stl_plan};
    use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
    let unreadable = CadImportRefusal::Unreadable(format);
    let text = || cad_file_text_from_payload(payload).ok_or(unreadable.clone());
    let bytes = || cad_file_bytes_from_payload(payload).ok_or(unreadable.clone());
    match format {
        CadImportFormat::Step => step_plan(&text()?),
        CadImportFormat::Ifc => ifc_plan(&text()?),
        CadImportFormat::Obj => obj_plan(&text()?),
        CadImportFormat::Stl => stl_plan(&bytes()?),
        CadImportFormat::Glb => gltf_plan(&bytes()?, "object-glb"),
        CadImportFormat::Gltf => gltf_plan(&bytes()?, "object-gltf"),
        CadImportFormat::Ply => mesh_file_plan(&bytes()?, SemioMeshFormat::Ply, "object-ply"),
        CadImportFormat::Dxf => mesh_file_plan(&bytes()?, SemioMeshFormat::Dxf, "object-dxf"),
        CadImportFormat::Dwg => mesh_file_plan(&bytes()?, SemioMeshFormat::Dwg, "object-dwg"),
        CadImportFormat::Scene => None,
    }
    .ok_or(unreadable)
}

/// 🌐️ Parses a spatial scene file's JSON text; text that is not JSON is a typed refusal, never a raw string.
pub fn decode_cad_import_scene(text: &str) -> Result<DslValue, CadImportRefusal> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| CadImportRefusal::Unreadable(CadImportFormat::Scene))
}
//#endregion 🔖️Decode

/// 🕳️ What an import of `format` does not carry into the model, as English and German sentences: the format's own limits, then what this file lacked.
pub fn cad_import_losses(format: CadImportFormat, objects: &[CadImportedObject]) -> Vec<(String, String)> {
    use CadImportFormat::{Dwg, Dxf, Glb, Gltf, Ifc, Obj, Ply, Stl};
    let name = format.id().to_ascii_uppercase();
    let mut losses = Vec::new();
    let mut say = |en: &str, de: &str| losses.push((format!("{name}: {en}"), format!("{name}: {de}")));
    if matches!(format, Glb | Gltf | Obj | Stl | Ply | Dxf | Dwg) {
        say("the geometry arrives as faceted solids; curved surfaces stay triangles.", "Die Geometrie kommt als facettierte Körper an; gekrümmte Flächen bleiben Dreiecke.");
    }
    if matches!(format, Obj | Stl | Ply | Dxf | Dwg) {
        say("the file states no unit; its numbers were read as metres.", "Die Datei nennt keine Einheit; ihre Zahlen wurden als Meter gelesen.");
    }
    if matches!(format, Dxf | Dwg) {
        say("only faces were imported; lines, arcs and text were not.", "Nur Flächen wurden importiert; Linien, Bögen und Texte nicht.");
    }
    if format == Ifc {
        say("geometry, names, layers and colours were imported; properties and the spatial structure were not.", "Geometrie, Namen, Ebenen und Farben wurden importiert; Eigenschaften und die räumliche Struktur nicht.");
    }
    if objects.iter().any(|object| object.assumed_unit) {
        say("no readable length unit; numbers were read as metres.", "Keine lesbare Längeneinheit; die Zahlen wurden als Meter gelesen.");
    }
    let open = objects.iter().filter(|object| object.open_mesh).count();
    if open > 0 {
        say(&format!("{open} object(s) have a mesh that is not closed and were imported as surfaces; union, difference and intersection need a closed body."), &format!("{open} Objekt(e) haben ein nicht geschlossenes Netz und wurden als Flächen importiert; Vereinigung, Differenz und Schnitt brauchen einen geschlossenen Körper."));
    }
    let skipped: usize = objects.iter().map(|object| object.skipped).sum();
    if skipped > 0 {
        say(&format!("{skipped} part(s) of the file could not be read and are missing."), &format!("{skipped} Teil(e) der Datei konnten nicht gelesen werden und fehlen."));
    }
    losses
}

/// 🎁️ What one admitted file decodes to: objects placed into the addressed pane's model, or a whole spatial document that replaces the open one.
pub enum CadImportDecoded {
    Objects(Vec<CadImportedObject>),
    Document(DslValue),
}

/// 🧊️ The ONE decode of every CAD import route — the inline `importCadFile` command and the paged picker read the same way: an object format becomes objects, a scene a whole document, and a payload the format's reader refuses is a typed refusal.
pub fn decode_cad_import(format: CadImportFormat, payload: &DslValue) -> Result<CadImportDecoded, CadImportRefusal> {
    match format {
        CadImportFormat::Scene => {
            let text = cad_file_text_from_payload(payload).ok_or(CadImportRefusal::Unreadable(format))?;
            decode_cad_import_scene(&text).map(CadImportDecoded::Document)
        }
        _ => decode_cad_import_objects(format, payload).map(CadImportDecoded::Objects),
    }
}

//#region 🔖️Target
/// 🎯️ The picker's trusted target as the fixed words the paged original-media route carries beside the pending file: the pane the imported object lands in.
pub fn cad_import_target_words(pane: CadPaneId) -> [u64; 8] {
    let mut words = [0; 8];
    words[0] = match pane {
        CadPaneId::Shape => 0,
        CadPaneId::Building => 1,
        CadPaneId::Energy => 2,
        CadPaneId::StructureClassic => 3,
    };
    words
}

/// 🎯️ The pane a picker target names; `None` for words no pane has.
pub fn cad_import_target_pane(words: [u64; 8]) -> Option<CadPaneId> {
    if words[1..].iter().any(|word| *word != 0) {
        return None;
    }
    match words[0] {
        0 => Some(CadPaneId::Shape),
        1 => Some(CadPaneId::Building),
        2 => Some(CadPaneId::Energy),
        3 => Some(CadPaneId::StructureClassic),
        _ => None,
    }
}
//#endregion 🔖️Target
