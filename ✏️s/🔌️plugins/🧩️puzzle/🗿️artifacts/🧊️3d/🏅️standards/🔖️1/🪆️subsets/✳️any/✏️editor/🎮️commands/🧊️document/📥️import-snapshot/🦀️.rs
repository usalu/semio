//! 📄️ (`Effect::RequestFileOpen` → one `importSnapshot {payload, name, chunk, chunkCount}` per `IMPORT_CHUNK_BYTES` page)
//! 📥 Loads an imported scene_snapshot JSON file as the whole document (`Effect::LoadDocument`, outside history). The host's chunked inbound lane
//! is reassembled by the framework before this action runs (`semio_framework::kernel::ImportStaging`, admitted in the
//! SDK's `dispatch_action`), so the action reads ONE whole `payload`; an agent may hand the scene_snapshot inline as a
//! inline `payload` object instead.
//!
//! 🧾️ Before ticket 26/09/02 wave B59 a 145 924-byte import produced no edit, no row and no notice (the retained job's
//! wire ladder spent one host step per byte, `PUZZLE_COMMAND_WIRE_SCAN_STRIDE_BYTES`), so every refusal here answers
//! with a named, localized notice.

use {semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_snapshot_from_host_snapshot, semio_s_artifact_puzzle_3d_editor_session::Puzzle3dActionCtx, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dSceneSnapshot, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_SCENE_SNAPSHOT_SCHEMA};
use semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_TOTAL_BYTES;
use semio_s_artifact_puzzle_3d_io::assembly::part_object;
pub use semio_s_artifact_puzzle_3d_io::catalog_bundles::{CATALOG_ARCHIVE_BYTES, CATALOG_MANIFEST_BYTES, decode_catalog_bundle};
use semio_s_artifact_puzzle_3d_io::catalog_bundles::resolve_host_staged_catalog;
use semio_s_artifact_puzzle_3d_io::import::deserializers::artifacts::zip::v2_0::any::deserialize_bytes as deserialize_zip;
use semio_s_artifact_puzzle_3d_mutations_object::create_object::mutation::create_object;
use semio_s_plugin_puzzle_assembly::delivery::{part_name, upload, Upload};

use semio_framework_pack_json::parse;

use semio_framework_pack_json::Value;
use semio_plugin::kernel::Effect;
use semio_framework_value::FromValue;
use semio_framework::kernel::IMPORT_ARGUMENT_PAYLOAD;

/// 🚫️ Why one import was refused. Every arm becomes a localized shell notice — never a silent no-op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle3dImportFault {
    /// 📦️ The file is larger than [`PUZZLE_IMPORT_TOTAL_BYTES`], the budget one export may stream — so a file this
    /// app wrote is always a file this app can read back.
    Capacity,
    /// 🔤️ The file is not one JSON object, or not a puzzle 3D document.
    Payload,
    /// 📦️ The portable catalog or one of its declared attachments is invalid.
    CatalogArchive,
}

impl Puzzle3dImportFault {
    /// 🏷️ Stable code, mirrored by the unit laws.
    pub fn code(self) -> &'static str {
        match self {
            Self::Capacity => "puzzle3d-import-capacity",
            Self::Payload => "puzzle3d-import-payload",
            Self::CatalogArchive => "puzzle3d-import-catalog-archive",
        }
    }
}

/// 📥️ The JSON object an import carries: the whole picked file as `payload`, or an inline `payload` object.
pub fn puzzle3d_import_value(args: &Value) -> Result<Value, Puzzle3dImportFault> {
    match args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str) {
        Some(text) if text.len() > PUZZLE_IMPORT_TOTAL_BYTES => Err(Puzzle3dImportFault::Capacity),
        Some(text) => parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().filter(|value| value.as_object().is_some()).ok_or(Puzzle3dImportFault::Payload),
        None => {
            let payload = args.get(IMPORT_ARGUMENT_PAYLOAD).filter(|value| value.as_object().is_some()).ok_or(Puzzle3dImportFault::Payload)?;
            if semio_framework_pack_json::bounded_json_len(payload, PUZZLE_IMPORT_TOTAL_BYTES).is_none() { return Err(Puzzle3dImportFault::Capacity); }
            Ok(payload.clone())
        },
    }
}

/// 📥️ The localized notice one refused import publishes, then the abort that keeps the document and the history
/// untouched.
fn refuse(ctx: &mut Puzzle3dActionCtx<'_>, fault: Puzzle3dImportFault) {
    match fault {
        Puzzle3dImportFault::Capacity => ctx.notice(|labels| labels.import_too_large.as_str()),
        Puzzle3dImportFault::Payload => ctx.notice(|labels| labels.import_invalid.as_str()),
        Puzzle3dImportFault::CatalogArchive => ctx.notice(|labels| labels.import_catalog_invalid.as_str()),
    }
    ctx.abort = true;
}

/// 🔤️ The JSON object of one document text within the import budget.
pub fn puzzle3d_import_text(text: &str) -> Result<Value, Puzzle3dImportFault> {
    if text.len() > PUZZLE_IMPORT_TOTAL_BYTES {
        return Err(Puzzle3dImportFault::Capacity);
    }
    parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().filter(|value| value.as_object().is_some()).ok_or(Puzzle3dImportFault::Payload)
}

/// 🧊️ Adds a glTF or GLB file as one new object: an ordinary, undoable `create-object`.
fn import_part_object(ctx: &mut Puzzle3dActionCtx<'_>, name: &str, bytes: &[u8]) {
    let existing: Vec<&str> = ctx.scene.scene_snapshot.objects.iter().map(|object| object.id.as_str()).collect();
    match part_object(&part_name(name), bytes, &existing) {
        Ok(object) => ctx.artifact_mutations.push(create_object(object, None)),
        Err(_) => refuse(ctx, Puzzle3dImportFault::Payload),
    }
}

/// 🌱️ The sanctioned whole-document replacement: the imported `document` as a pack plus a fresh, edit-free op log. A
/// natural-file import is the load path, not a mutation — it carries no inverse and journals no history row.
pub fn puzzle3d_load_document_effect(document: &semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot) -> Effect {
    let pack = <semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr(semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_PLAY_APP_ID, semio_s_artifact_puzzle_3d_model::PUZZLE_3D_SCHEMA));
    Effect::LoadDocument { pack, spr }
}

fn staged_catalog_value(args: &Value, portable: bool) -> Result<Value, Puzzle3dImportFault> {
    if !portable || args.get("fileCatalog").and_then(Value::as_str) != Some("manifest") {
        return Err(Puzzle3dImportFault::CatalogArchive);
    }
    let payload = args.get(IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str).ok_or(Puzzle3dImportFault::CatalogArchive)?;
    let assets = args.get("fileCatalogAssets").and_then(Value::as_str).ok_or(Puzzle3dImportFault::CatalogArchive)?;
    if payload.len() > CATALOG_MANIFEST_BYTES || assets.len() > CATALOG_MANIFEST_BYTES {
        return Err(Puzzle3dImportFault::Capacity);
    }
    resolve_host_staged_catalog(payload, assets).map_err(|_| Puzzle3dImportFault::CatalogArchive)
}

/// 📥️ Loads a scene snapshot or merges a portable catalog into the current document.
pub fn import_snapshot(ctx: &mut Puzzle3dActionCtx<'_>, args: Option<&Value>) {
    let name = args.and_then(|args| args.get("name")).and_then(Value::as_str).unwrap_or_default();
    let payload = args.and_then(|args| args.get(IMPORT_ARGUMENT_PAYLOAD)).and_then(Value::as_str);
    let lower = name.to_ascii_lowercase();
    let portable_catalog = lower.ends_with(".puzzle-catalog.zip");
    let staged = args.filter(|args| args.get("fileCatalog").is_some() || args.get("fileCatalogAssets").is_some());
    let opened = if let Some(staged) = staged {
        staged_catalog_value(staged, portable_catalog)
    } else {
        if portable_catalog && payload.is_some_and(|text| text.len() > CATALOG_ARCHIVE_BYTES.div_ceil(3) * 4 + 256) {
            return refuse(ctx, Puzzle3dImportFault::Capacity);
        }
        if portable_catalog && payload.is_none() { return refuse(ctx, Puzzle3dImportFault::CatalogArchive); }
        let file = payload.filter(|payload| payload.starts_with("data:") || lower.ends_with(".gltf") || lower.ends_with(".glb") || portable_catalog);
        match file.map(|payload| upload(name, payload)) {
            None => args.ok_or(Puzzle3dImportFault::Payload).and_then(puzzle3d_import_value),
            Some(Some(Upload::Document(text))) if !portable_catalog => puzzle3d_import_text(&text),
            Some(Some(Upload::Part(bytes))) if !portable_catalog => return import_part_object(ctx, name, &bytes),
            Some(Some(Upload::Archive(bytes))) if portable_catalog => {
                if bytes.len() > CATALOG_ARCHIVE_BYTES { return refuse(ctx, Puzzle3dImportFault::Capacity); }
                decode_catalog_bundle(&bytes).map_err(|_| Puzzle3dImportFault::CatalogArchive)
            }
            Some(Some(Upload::Archive(bytes))) if bytes.len() > PUZZLE_IMPORT_TOTAL_BYTES => Err(Puzzle3dImportFault::Capacity),
            Some(Some(Upload::Archive(bytes))) => match deserialize_zip(&bytes) {
                Ok(document) => return ctx.effects.push(puzzle3d_load_document_effect(&document)),
                Err(_) => Err(Puzzle3dImportFault::Payload),
            },
            Some(_) if portable_catalog => Err(Puzzle3dImportFault::CatalogArchive),
            Some(_) => Err(Puzzle3dImportFault::Payload),
        }
    };
    let value = match opened {
        Ok(value) => value,
        Err(fault) => return refuse(ctx, fault),
    };
    if value.get("schema").and_then(Value::as_str) == Some("manifest") && (lower.ends_with(".puzzle-catalog.json") || value.get("objectKinds").is_some()) {
        match semio_s_artifact_puzzle_3d_mutations::catalog_import_operations(ctx.base, &value) {
            Ok(operations) => ctx.artifact_mutations.extend(operations),
            Err(_) if portable_catalog => refuse(ctx, Puzzle3dImportFault::CatalogArchive),
            Err(_) => refuse(ctx, Puzzle3dImportFault::Payload),
        }
        return;
    }
    if !matches!(value.get("schema").and_then(Value::as_str), Some(semio_s_artifact_puzzle_3d_model::PUZZLE_3D_SCHEMA | PUZZLE3D_SCENE_SNAPSHOT_SCHEMA)) {
        return refuse(ctx, Puzzle3dImportFault::Payload);
    }
    let Ok(scene_snapshot) = Puzzle3dSceneSnapshot::from_value(semio_framework_pack_json::to_dsl_value(&value)) else {
        return refuse(ctx, Puzzle3dImportFault::Payload);
    };
    let Ok(document) = puzzle3d_snapshot_from_host_snapshot(&scene_snapshot) else {
        return refuse(ctx, Puzzle3dImportFault::Payload);
    };
    ctx.effects.push(puzzle3d_load_document_effect(&document));
}
