//! 📜️ history), never a mutation and never a difference of the imported board against the current one. The host's chunked inbound lane
//! 📥 Loads an imported snapshot JSON file as the whole document — the artifact's load path (`Effect::LoadDocument`, outside
//! (`Effect::RequestFileOpen` → one `importSnapshot {payload, name, chunk, chunkCount}` per
//! `IMPORT_CHUNK_BYTES` page) is reassembled by the framework before this action runs
//! (`semio_framework::kernel::ImportStaging`, admitted in the SDK's `dispatch_action`), so the action reads
//! one whole `payload`, which may contain picked JSON text or an explicit inline snapshot object.

use {crate::editor::puzzle2d::snapshot::puzzle2d_load_document_effect, crate::editor::puzzle2d::interaction::Puzzle2dActionCtx, crate::editor::puzzle2d::snapshot::PUZZLE2D_BOARD_SNAPSHOT_SCHEMA};
use crate::retained_command::PUZZLE_IMPORT_TOTAL_BYTES;
use semio_framework::kernel::UiDirtyScope;
use semio_framework::kernel::IMPORT_ARGUMENT_PAYLOAD;
use semio_framework_pack_json::Value;
use semio_framework::kernel::Effect;
use semio_s_artifact_puzzle_2d_text_inverse::standards::v1::subsets::any::io::import::deserializers::board::{read_board, BoardFormat};

//#region 🔖️Vocabulary
/// 🚫️ Why one import was refused — every arm becomes a localized shell notice, never a silent no-op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle2dImportFault {
    /// 📦️ The file is larger than [`PUZZLE_IMPORT_TOTAL_BYTES`], the budget one export may stream.
    Capacity,
    /// 🔤️ The file is not one JSON object, or not a puzzle 2d snapshot.
    Payload,
}

impl Puzzle2dImportFault {
    /// 🏷️ Stable code, mirrored by the unit laws.
    pub fn code(self) -> &'static str {
        match self {
            Self::Capacity => "puzzle2d-import-capacity",
            Self::Payload => "puzzle2d-import-payload",
        }
    }
}
//#endregion 🔖️Vocabulary

//#region 🔖️File
/// 📄️ A file the shell opened or a user dropped, told apart by its extension.
pub enum Puzzle2dOpenedFile {
    Json(String),
    Dsl(String),
    Picture(Vec<u8>, BoardFormat),
}

/// 📥️ The opened file behind a `data:` payload; `None` for the inline JSON forms [`puzzle2d_import_value`] reads.
pub fn puzzle2d_opened_file(args: &Value) -> Result<Option<Puzzle2dOpenedFile>, Puzzle2dImportFault> {
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    let Some(payload) = text(IMPORT_ARGUMENT_PAYLOAD).or_else(|| text("contents")).filter(|payload| payload.starts_with("data:")) else { return Ok(None) };
    if payload.len() > PUZZLE_IMPORT_TOTAL_BYTES {
        return Err(Puzzle2dImportFault::Capacity);
    }
    let (header, body) = payload.split_once(',').ok_or(Puzzle2dImportFault::Payload)?;
    let bytes = if header.ends_with(";base64") { base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|_| Puzzle2dImportFault::Payload)? } else { body.as_bytes().to_vec() };
    let name = text("name").or_else(|| text("filename")).unwrap_or_default();
    if let Some(format) = BoardFormat::from_name(name) {
        return Ok(Some(Puzzle2dOpenedFile::Picture(bytes, format)));
    }
    let content = String::from_utf8(bytes).map_err(|_| Puzzle2dImportFault::Payload)?;
    Ok(Some(if name.to_ascii_lowercase().ends_with(".txt") { Puzzle2dOpenedFile::Dsl(content) } else { Puzzle2dOpenedFile::Json(content) }))
}

fn refuse(ctx: &mut Puzzle2dActionCtx<'_>, fault: Puzzle2dImportFault) {
    match fault {
        Puzzle2dImportFault::Capacity => ctx.notice(|labels| labels.import_too_large.as_str()),
        Puzzle2dImportFault::Payload => ctx.notice(|labels| labels.import_invalid.as_str()),
    }
    *ctx.ui_scope = UiDirtyScope::None;
}

fn import_picture(ctx: &mut Puzzle2dActionCtx<'_>, bytes: &[u8], format: BoardFormat) {
    let Ok(read) = read_board(bytes, format) else { return refuse(ctx, Puzzle2dImportFault::Payload) };
    ctx.effects.push(puzzle2d_load_document_effect(&read.value));
    let lines: Vec<&str> = read.notices.iter().filter_map(|notice| notice.text.in_locale(ctx.locale)).collect();
    if !lines.is_empty() {
        ctx.effects.push(Effect::Notify { message: lines.join(" ") });
    }
}

fn import_dsl(ctx: &mut Puzzle2dActionCtx<'_>, text: &str) {
    match <crate::Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
        Ok(document) => ctx.effects.push(puzzle2d_load_document_effect(&document)),
        Err(_) => refuse(ctx, Puzzle2dImportFault::Payload),
    }
}
//#endregion 🔖️File

//#region 🔖️Command
/// 📥 The snapshot an import carries: the picked JSON text or an inline object in `payload` —
/// accepted only when its explicit schema is Puzzle 2d, or its schema-free nodes form an array.
pub fn puzzle2d_import_value(args: &Value) -> Result<Value, Puzzle2dImportFault> {
    let value = match args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str) {
        Some(text) if text.len() > PUZZLE_IMPORT_TOTAL_BYTES => return Err(Puzzle2dImportFault::Capacity),
        Some(text) => semio_framework_pack_json::from_json_str::<Value>(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| Puzzle2dImportFault::Payload)?,
        None => {
            let payload = args.get(IMPORT_ARGUMENT_PAYLOAD).filter(|value| value.as_object().is_some()).ok_or(Puzzle2dImportFault::Payload)?;
            if semio_framework_pack_json::bounded_json_len(payload, PUZZLE_IMPORT_TOTAL_BYTES).is_none() { return Err(Puzzle2dImportFault::Capacity); }
            payload.clone()
        },
    };
    let nodes = value.get("nodes");
    let is_snapshot = match value.get("schema") {
        Some(schema) => schema.as_str() == Some(PUZZLE2D_BOARD_SNAPSHOT_SCHEMA) && nodes.is_none_or(|nodes| nodes.as_array().is_some()),
        None => nodes.is_some_and(|nodes| nodes.as_array().is_some()),
    };
    if !is_snapshot {
        return Err(Puzzle2dImportFault::Payload);
    }
    Ok(value)
}

/// 📥 Loads the imported snapshot as the whole document through the load path; every refusal — a file too large, not a
/// puzzle 2d snapshot, or one the typed model refuses — publishes a named, localized notice and changes nothing.
pub fn import_snapshot(ctx: &mut Puzzle2dActionCtx<'_>, args: Option<&Value>) {
    let opened = match args.map(puzzle2d_opened_file).transpose() {
        Ok(opened) => opened.flatten(),
        Err(fault) => return refuse(ctx, fault),
    };
    let inline;
    let args = match opened {
        Some(Puzzle2dOpenedFile::Picture(bytes, format)) => return import_picture(ctx, &bytes, format),
        Some(Puzzle2dOpenedFile::Dsl(text)) => return import_dsl(ctx, &text),
        Some(Puzzle2dOpenedFile::Json(text)) => {
            inline = semio_framework_pack_json::Value::Object(std::iter::once((IMPORT_ARGUMENT_PAYLOAD.into(), Value::String(text))).collect());
            Some(&inline)
        }
        None => args,
    };
    let mut snapshot = match args.ok_or(Puzzle2dImportFault::Payload).and_then(puzzle2d_import_value) {
        Ok(snapshot) => snapshot,
        Err(fault) => return refuse(ctx, fault),
    };
    if let Some(object) = snapshot.as_object_mut() {
        if !object.contains_key("schema") {
            object.insert("schema", Value::String(PUZZLE2D_BOARD_SNAPSHOT_SCHEMA.into()));
        }
        if !object.contains_key("edges") {
            object.insert("edges", Value::Array(Vec::new()));
        }
    }
    let Ok(document) = <crate::Puzzle2dSnapshot as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&snapshot)) else {
        ctx.notice(|labels| labels.import_invalid.as_str());
        *ctx.ui_scope = UiDirtyScope::None;
        return;
    };
    ctx.effects.push(puzzle2d_load_document_effect(&document));
}
//#endregion 🔖️Command
