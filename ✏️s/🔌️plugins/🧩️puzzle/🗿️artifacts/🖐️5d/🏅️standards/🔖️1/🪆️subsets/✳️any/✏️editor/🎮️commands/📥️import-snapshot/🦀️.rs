//! 📄️ (`Effect::RequestFileOpen` → one `importSnapshot {payload, name, chunk, chunkCount}` per `IMPORT_CHUNK_BYTES` page)
//! 📥 Loads an imported puzzle 5d JSON or zip file as the whole document (`Effect::LoadDocument`, outside history) and
//! turns a glTF or GLB file into one new part (`create-part`, in history). The host's chunked inbound lane
//! is reassembled by the framework before this action runs (`semio_framework::kernel::ImportStaging`, admitted in the
//! SDK's `dispatch_action`), so the action reads ONE whole `payload`; an agent may hand the document inline as a
//! inline `payload` object instead.

use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::interaction::Puzzle5dActionCtx;
use semio_s_artifact_puzzle_5d_mut_any_8::editor::puzzle5d::entities::{Puzzle5dDocument, PUZZLE5D_SCHEMA};




use semio_s_artifact_puzzle_5d_mut_any_4::standards::v1::subsets::any::schema::mutations::create_part::create_part;
use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::io::assembly::part_object;
use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any as zip_in;
use semio_s_plugin_puzzle_assembly::delivery::{part_name, upload, Upload};
use semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_TOTAL_BYTES;
use semio_framework_pack_json::Value;
use semio_framework::kernel::Effect;
use semio_framework::kernel::IMPORT_ARGUMENT_PAYLOAD;
use semio_framework_value::FromValue;

//#region 🔖️Vocabulary
/// 🚫️ Why one import was refused. Every arm becomes a localized shell notice — never a silent no-op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle5dImportFault {
    /// 📦️ The file is larger than [`PUZZLE_IMPORT_TOTAL_BYTES`], the budget one export may stream — so a file this
    /// app wrote is always a file this app can read back. Capsule Dream is above it and is refused with a notice, in
    /// both directions.
    Capacity,
    /// 🔤️ The file is not one JSON object, or not a puzzle 5d document.
    Payload,
}

impl Puzzle5dImportFault {
    /// 🏷️ Stable code, mirrored by the unit laws.
    pub fn code(self) -> &'static str {
        match self {
            Self::Capacity => "puzzle5d-import-capacity",
            Self::Payload => "puzzle5d-import-payload",
        }
    }
}
//#endregion 🔖️Vocabulary

//#region 🔖️Command
/// 🔎️ A puzzle 5d document: one JSON object carrying its `schema`, or a `parts` array.
fn is_document(value: &Value) -> bool {
    let Some(object) = value.as_object() else { return false };
    let parts = object.get("parts");
    let identity = match object.get("schema") {
        Some(schema) => schema.as_str() == Some(PUZZLE5D_SCHEMA),
        None => parts.is_some_and(|parts| parts.as_array().is_some()),
    };
    identity && parts.is_none_or(|parts| parts.as_array().is_some())
}

/// 📥 Decodes one whole file into a puzzle 5d document value — the decode every import runs, whatever its size.
pub fn puzzle5d_decode_document(text: &str) -> Result<Value, Puzzle5dImportFault> {
    semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().filter(is_document).ok_or(Puzzle5dImportFault::Payload)
}

/// 📥 The document an import carries: the whole picked file as `payload` (within [`PUZZLE_IMPORT_TOTAL_BYTES`]), or
/// an inline `payload` object — admitted only when it really is a puzzle 5d document.
pub fn puzzle5d_import_value(args: &Value) -> Result<Value, Puzzle5dImportFault> {
    match args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str) {
        Some(text) if text.len() > PUZZLE_IMPORT_TOTAL_BYTES => Err(Puzzle5dImportFault::Capacity),
        Some(text) => puzzle5d_decode_document(text),
        None => {
            let inline = args.get(IMPORT_ARGUMENT_PAYLOAD).ok_or(Puzzle5dImportFault::Payload)?;
            if !is_document(inline) {
                return Err(Puzzle5dImportFault::Payload);
            }
            if semio_framework_pack_json::bounded_json_len(inline, PUZZLE_IMPORT_TOTAL_BYTES).is_none() {
                return Err(Puzzle5dImportFault::Capacity);
            }
            Ok(inline.clone())
        }
    }
}

/// 📎️ Reads bounded JSON from either the host's data URL transport or a raw text delivery.
pub fn puzzle5d_picked_json(args: &Value, limit: usize) -> Result<std::borrow::Cow<'_, str>, Puzzle5dImportFault> {
    use std::borrow::Cow;

    let text = args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str).ok_or(Puzzle5dImportFault::Payload)?;
    if !text.starts_with("data:") {
        return if text.len() <= limit { Ok(Cow::Borrowed(text)) } else { Err(Puzzle5dImportFault::Capacity) };
    }
    if text.len() > limit.saturating_mul(3).saturating_add(256) {
        return Err(Puzzle5dImportFault::Capacity);
    }
    let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
    match upload(name, text) {
        Some(Upload::Document(document)) if document.len() <= limit => Ok(Cow::Owned(document)),
        Some(Upload::Document(_)) => Err(Puzzle5dImportFault::Capacity),
        _ => Err(Puzzle5dImportFault::Payload),
    }
}

/// 🌱️ The sanctioned whole-document replacement: the imported `document` as a pack plus a fresh, edit-free op log. A
/// natural-file import is the load path, not a mutation — it carries no inverse and journals no history row.
pub fn puzzle5d_load_document_effect(document: &semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::snapshot::Puzzle5dSnapshot) -> Effect {
    let pack = <semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::snapshot::Puzzle5dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr(semio_s_artifact_puzzle_5d_mut_any_8::editor::puzzle5d::entities::PUZZLE5D_PLAY_APP_ID, semio_s_artifact_puzzle_5d_snapshot::PUZZLE_5D_SCHEMA));
    Effect::LoadDocument { pack, spr }
}

/// 📥 Imports one picked, dropped or inline file: a glTF part joins the document, a JSON or zip document replaces it;
/// every refusal publishes a named, localized notice and leaves the document and the history untouched.
pub fn import_snapshot(ctx: &mut Puzzle5dActionCtx<'_>, args: Option<&Value>) {
    let Some(args) = args else { return refuse(ctx, Puzzle5dImportFault::Payload) };
    let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
    let lower = name.to_ascii_lowercase();
    let picked = args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str).filter(|payload| payload.starts_with("data:") || lower.ends_with(".gltf") || lower.ends_with(".glb"));
    let Some(payload) = picked else {
        return load_value(ctx, puzzle5d_import_value(args));
    };
    match upload(name, payload) {
        Some(Upload::Part(bytes)) => import_part_bytes(ctx, name, &bytes),
        Some(Upload::Archive(bytes)) if bytes.len() <= PUZZLE_IMPORT_TOTAL_BYTES => match zip_in::deserialize_bytes(&bytes) {
            Ok(snapshot) => ctx.effects.push(puzzle5d_load_document_effect(&snapshot)),
            Err(_) => refuse(ctx, Puzzle5dImportFault::Payload),
        },
        Some(Upload::Archive(_)) => refuse(ctx, Puzzle5dImportFault::Capacity),
        Some(Upload::Document(text)) if text.len() <= PUZZLE_IMPORT_TOTAL_BYTES => load_value(ctx, puzzle5d_decode_document(&text)),
        Some(Upload::Document(_)) => refuse(ctx, Puzzle5dImportFault::Capacity),
        None => refuse(ctx, Puzzle5dImportFault::Payload),
    }
}

/// 🧩️ One `create-part` for a picked glTF file, under an id no part holds.
fn import_part_bytes(ctx: &mut Puzzle5dActionCtx<'_>, name: &str, bytes: &[u8]) {
    if bytes.len() > PUZZLE_IMPORT_TOTAL_BYTES {
        return refuse(ctx, Puzzle5dImportFault::Capacity);
    }
    let existing: Vec<&str> = ctx.scene.document.parts.iter().map(|part| part.id.as_str()).collect();
    match part_object(&part_name(name), bytes, &existing) {
        Ok(part) => ctx.artifact_mutations.push(create_part(part, None)),
        Err(_) => refuse(ctx, Puzzle5dImportFault::Payload),
    }
}

/// 🌱️ A decoded JSON root as the whole-document load it stands for.
fn load_value(ctx: &mut Puzzle5dActionCtx<'_>, outcome: Result<Value, Puzzle5dImportFault>) {
    let document: Puzzle5dDocument = match outcome.and_then(|value| Puzzle5dDocument::from_value(semio_framework_pack_json::to_dsl_value(&value)).map_err(|_| Puzzle5dImportFault::Payload)) {
        Ok(document) => document,
        Err(fault) => return refuse(ctx, fault),
    };
    let Ok(typed) = semio_s_artifact_puzzle_5d_mut_any_8::editor::puzzle5d::entities::puzzle5d_snapshot_from_document(&document) else {
        return refuse(ctx, Puzzle5dImportFault::Payload);
    };
    ctx.effects.push(puzzle5d_load_document_effect(&typed));
}

/// 📥️ The one localized notice a refused import publishes, then the abort that keeps the document and the history
/// untouched.
fn refuse(ctx: &mut Puzzle5dActionCtx<'_>, fault: Puzzle5dImportFault) {
    match fault {
        Puzzle5dImportFault::Capacity => ctx.notice(|labels| labels.import_too_large.as_str()),
        Puzzle5dImportFault::Payload => ctx.notice(|labels| labels.import_invalid.as_str()),
    }
    ctx.abort = true;
}
//#endregion 🔖️Command
