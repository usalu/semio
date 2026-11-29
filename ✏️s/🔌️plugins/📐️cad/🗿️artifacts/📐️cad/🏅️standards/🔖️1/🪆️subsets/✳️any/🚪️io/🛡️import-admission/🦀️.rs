//! 🛡️ CAD import admission: which file formats the import routes accept, how many bytes they accept, and the typed refusals they answer instead of guessing. See [`super`].

use semio_framework_diagnostic::{Fault, FaultCode, FaultOrigin};
use semio_framework_value::DslValue;

use super::{cad_file_bytes_from_payload, cad_file_text_from_payload, import_cad_document_by_extension, import_glb_object, import_obj_object, import_step_object, import_stl_object, CadImportedObject};

//#region 🔖️Limits
/// 📏️ The most payload bytes one CAD import route accepts — the retained raw-wire ceiling of the command and media routes.
pub const CAD_IMPORT_MAXIMUM_BYTES: usize = semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES;

/// 🍰️ The payload bytes one charged slice of an import job covers.
pub const CAD_IMPORT_SLICE_BYTES: usize = 4096;

/// 🍰️ How many slices a payload of `bytes` is charged in.
pub fn cad_import_slices(bytes: usize) -> usize {
    bytes.div_ceil(CAD_IMPORT_SLICE_BYTES)
}
//#endregion 🔖️Limits

//#region 🔖️Format
/// 🗂️ The file formats the CAD import routes read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadImportFormat {
    Step,
    Obj,
    Stl,
    Glb,
    Scene,
    Dwg,
}

impl CadImportFormat {
    pub const ALL: [CadImportFormat; 6] = [Self::Step, Self::Obj, Self::Stl, Self::Glb, Self::Scene, Self::Dwg];

    /// 🏷️ The format id fault notices and language-agnostic fixtures name.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::Obj => "obj",
            Self::Stl => "stl",
            Self::Glb => "glb",
            Self::Scene => "scene",
            Self::Dwg => "dwg",
        }
    }

    /// 🚪️ The stdio kind this format is declared under in `CAD_IMPORT_STDIO_KINDS` — what Open File offers.
    pub const fn stdio_kind(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::Obj => "obj",
            Self::Stl => "stl",
            Self::Glb => "glb",
            Self::Scene => "json",
            Self::Dwg => "dwg",
        }
    }

    /// 🔎️ The format a file name's extension declares, ignoring case; `None` for every other extension.
    pub fn of_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let extension = lower.rsplit_once('.')?.1;
        Some(match extension {
            "stp" | "step" => Self::Step,
            "obj" => Self::Obj,
            "stl" => Self::Stl,
            "glb" => Self::Glb,
            "json" => Self::Scene,
            "dwg" => Self::Dwg,
            _ => return None,
        })
    }

    pub const fn is_object(self) -> bool {
        matches!(self, Self::Step | Self::Obj | Self::Stl | Self::Glb)
    }
}
//#endregion 🔖️Format

//#region 🔖️Refusal
/// 🚫️ Why an import route refuses a file, before or while it is decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CadImportRefusal {
    Oversize { bytes: usize },
    UnknownFormat,
    Unreadable(CadImportFormat),
}

impl CadImportRefusal {
    pub const OVERSIZE_CODE: &'static str = "cad.import.oversize";
    pub const UNKNOWN_FORMAT_CODE: &'static str = "cad.import.unknown-format";
    pub const UNREADABLE_CODE: &'static str = "cad.import.unreadable";

    /// 🏷️ The fault code whose bilingual notice the editor declares.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Oversize { .. } => Self::OVERSIZE_CODE,
            Self::UnknownFormat => Self::UNKNOWN_FORMAT_CODE,
            Self::Unreadable(_) => Self::UNREADABLE_CODE,
        }
    }

    /// 📣️ The typed fault of this refusal for the file `name`, carrying the placeholder values its notice fills.
    pub fn fault(&self, name: &str) -> Fault {
        let fault = |message: String| Fault::new(FaultOrigin::App, FaultCode::new(self.code()), message).with_param("name", name);
        match self {
            Self::Oversize { bytes } => fault(format!("\"{name}\" holds {bytes} bytes; a CAD import accepts at most {CAD_IMPORT_MAXIMUM_BYTES}")).with_param("bytes", bytes.to_string()).with_param("maximum", CAD_IMPORT_MAXIMUM_BYTES.to_string()),
            Self::UnknownFormat => fault(format!("\"{name}\" is not a STEP, OBJ, STL, GLB, DWG or spatial scene JSON file")),
            Self::Unreadable(format) => fault(format!("\"{name}\" cannot be read as {}", format.id())).with_param("format", format.id()),
        }
    }
}

/// ✅️ Admits one file before any byte is decoded: a known format and a payload within [`CAD_IMPORT_MAXIMUM_BYTES`].
pub fn admit_cad_import(name: &str, payload_bytes: usize) -> Result<CadImportFormat, CadImportRefusal> {
    let format = CadImportFormat::of_name(name).ok_or(CadImportRefusal::UnknownFormat)?;
    if payload_bytes > CAD_IMPORT_MAXIMUM_BYTES {
        return Err(CadImportRefusal::Oversize { bytes: payload_bytes });
    }
    Ok(format)
}
//#endregion 🔖️Refusal

//#region 🔖️Decode
/// 🧊️ Decodes one admitted object file; a payload the format's reader refuses is a typed refusal, never a guess.
pub fn decode_cad_import_object(format: CadImportFormat, payload: &DslValue) -> Result<CadImportedObject, CadImportRefusal> {
    let unreadable = CadImportRefusal::Unreadable(format);
    match format {
        CadImportFormat::Step => import_step_object(&cad_file_text_from_payload(payload).ok_or(unreadable.clone())?),
        CadImportFormat::Obj => import_obj_object(&cad_file_text_from_payload(payload).ok_or(unreadable.clone())?),
        CadImportFormat::Stl => import_stl_object(&cad_file_bytes_from_payload(payload).ok_or(unreadable.clone())?),
        CadImportFormat::Glb => import_glb_object(&cad_file_bytes_from_payload(payload).ok_or(unreadable.clone())?),
        CadImportFormat::Scene | CadImportFormat::Dwg => None,
    }
    .ok_or(unreadable)
}

/// 🌐️ Parses a spatial scene file's JSON text; text that is not JSON is a typed refusal, never a raw string.
pub fn decode_cad_import_scene(text: &str) -> Result<DslValue, CadImportRefusal> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| CadImportRefusal::Unreadable(CadImportFormat::Scene))
}
//#endregion 🔖️Decode

/// 📐️ Decodes one admitted DWG drawing into a whole spatial document; a drawing stdio's reader refuses is a typed refusal.
pub fn decode_cad_import_dwg(payload: &DslValue) -> Result<DslValue, CadImportRefusal> {
    let unreadable = CadImportRefusal::Unreadable(CadImportFormat::Dwg);
    import_cad_document_by_extension("import.dwg", payload).ok_or(unreadable.clone())?.map_err(|_| unreadable)
}
