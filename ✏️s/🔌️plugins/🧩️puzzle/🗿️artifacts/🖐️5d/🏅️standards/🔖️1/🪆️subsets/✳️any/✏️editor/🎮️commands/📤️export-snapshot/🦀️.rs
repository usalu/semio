//! 📎️ `🧊️3d/…/📤️export-snapshot` and `◻️2d/…/📤️export-snapshot`: inline under one guest wire page,
//! 📤 Downloads the live document as JSON, txt, zip, a PNG board drawing or a glTF, OBJ, STL or PLY assembly — the 5d twin of
//! the framework's segmented-download lane above it, a notice above what one segmented download
//! may carry.

use crate::editor::puzzle5d::entities::Puzzle5dDocument;
use crate::retained_command::PUZZLE_COMMAND_OUTPUT_BYTES;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{gltf, obj, ply, png, stl, txt, zip};
use semio_framework_io_base64::base64_standard_encode;
use semio_framework_pack_json::Value;
use semio_s_plugin_puzzle_assembly::delivery::{download, language, loss_notice};
use semio_s_plugin_puzzle_assembly::{Exported, Loss};
use semio_plugin::app::ArtifactDownloadOutput;
use semio_plugin::app::ArtifactOutputChunks;
use semio_plugin::kernel::Effect;
use semio_plugin::Fault;
use semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES;

/// 📤 The download filename for one export: the document's own `label` as a slug
/// (`concrete-forest.json`, `nakagin-capsule-tower.json`, `capsule-dream.json`), so exporting two
/// different examples never lands as two files with one name. A document carrying no label keeps the
/// app-generic `puzzle-5d.json`.
pub fn puzzle5d_export_filename(document: &Puzzle5dDocument) -> String {
    let mut slug = String::new();
    for character in document.label.as_deref().unwrap_or_default().chars() {
        if character.is_ascii_alphanumeric() {
            slug.extend(character.to_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        return "puzzle-5d.json".into();
    }
    format!("{slug}.json")
}

/// 📏️ Largest export payload that may ride INLINE inside one `Effect::DownloadMediaExport`.
///
/// 🧊️ Derived, never a literal: it is the guest's own per-request contiguous ceiling
/// ([`GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`], one wasm page), and an inline effect payload is
/// exactly such a per-command block. The shipped examples sit astride this line — Concrete Forest
/// fits it, Nakagin Capsule Tower does not — so above it the payload goes through the framework's
/// segmented-download lane instead, which is what that lane exists for.
pub const fn puzzle5d_export_inline_budget_bytes() -> usize {
    GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES
}

/// 📤 The exported bytes of one document — the same projection `importSnapshot` round-trips.
pub fn puzzle5d_export_json(document: &Puzzle5dDocument) -> String {
    semio_framework_pack_json::to_json_string(document)
}

/// 📤 One inline host download. Only legal at or under [`puzzle5d_export_inline_budget_bytes`].
pub fn puzzle5d_export_inline_effect(filename: String, data: String) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: "application/json".into(), data, encoding: Some("utf-8".into()) }
}

/// 📏️ Largest export ONE segmented download may carry: this command's declared contract output
/// budget ([`PUZZLE_COMMAND_OUTPUT_BYTES`]), itself admitted against the framework's end-to-end
/// segmented cap — so the budget a payload is measured against is the SAME number the shard worker
/// and the host drain enforce, and an app can never declare a download larger than the wire admits.
pub fn puzzle5d_export_segmented_budget_bytes() -> Result<usize, Fault> {
    ArtifactOutputChunks::admit_maximum(PUZZLE_COMMAND_OUTPUT_BYTES)
}

/// 📤 The same download as a SEGMENTED output: the payload sliced into the wire's own
/// [`ArtifactOutputChunks::CHUNK_BYTES`] pages and sealed, so the host drains it one bounded chunk
/// per awaited turn instead of receiving the whole JSON as one inline effect field. `identity`
/// encoding, not `base64`: the payload is UTF-8 JSON and the drain writes identity chunks straight
/// through.
pub fn puzzle5d_export_segmented(filename: String, data: &str) -> Result<ArtifactDownloadOutput, Fault> {
    let budget = puzzle5d_export_segmented_budget_bytes()?;
    if data.len() > budget {
        return Err(Fault::from("puzzle5d-export-exceeds-declared-output-budget"));
    }
    let chunks = ArtifactOutputChunks::new(budget);
    for page in data.as_bytes().chunks(ArtifactOutputChunks::CHUNK_BYTES) {
        chunks.push(page.to_vec())?;
    }
    chunks.seal()?;
    ArtifactDownloadOutput::new(filename, "application/json", Some("identity".into()), chunks)
}

/// 📤 The one refusal an export above [`puzzle5d_export_segmented_budget_bytes`] gives.
///
/// 🧾️ A NOTICE, never a fault: a download that cannot be carried is an answer the user must read,
/// and a producer fault on this path surfaces as a dead job. Capsule Dream is this arm's live case.
pub fn puzzle5d_export_refusal(filename: &str, bytes: usize, budget: usize) -> String {
    format!("{filename} is {bytes} B, over the {budget} B one export may stream — export fewer parts")
}

/// 📤 What one `exportSnapshot` publishes: inline effects for a payload that fits one wire page,
/// the segmented output for anything larger, a NOTICE for a payload above what one segmented
/// download may carry, and the writer's own message when a format could not be written.
pub enum Puzzle5dExportPublication {
    Inline(Vec<Effect>),
    Segmented(ArtifactDownloadOutput),
    Refused(String),
    Failed(String),
}

/// 🎛️ The `format` argument of one export; JSON when none is given.
pub fn puzzle5d_export_format(args: Option<&Value>) -> String {
    args.and_then(|args| args.get("format")).and_then(Value::as_str).unwrap_or("json").to_string()
}

/// 📦️ One export in a foreign format: bytes, media type and what the format could not hold.
pub fn puzzle5d_export_bytes(document: &Puzzle5dDocument, format: &str) -> Result<(Vec<u8>, &'static str, Vec<Loss>), String> {
    let snapshot = crate::editor::puzzle5d::entities::puzzle5d_snapshot_from_document(document).map_err(|_| "puzzle5d-export-document-malformed".to_string())?;
    let assembled = |exported: Result<Exported, String>, media_type: &'static str| exported.map(|exported| (exported.bytes, media_type, exported.losses));
    match format {
        "glb" => assembled(gltf::v2_0::any::serialize_bytes(&snapshot), "model/gltf-binary"),
        "gltf" => assembled(gltf::v2_0::any::serialize_document(&snapshot), "model/gltf+json"),
        "obj" => assembled(obj::v3_0::any::serialize_bytes(&snapshot), "model/obj"),
        "stl" => assembled(stl::v_ascii::any::serialize_bytes(&snapshot), "model/stl"),
        "ply" => assembled(ply::v1_0::any::serialize_bytes(&snapshot), "model/ply"),
        "png" => png::v1_2::any::serialize_bytes(&snapshot).map(|bytes| (bytes, "image/png", Vec::new())).map_err(|error| error.to_string()),
        "txt" => txt::v_utf_8::any::serialize_bytes(&snapshot).map(|bytes| (bytes, "text/plain", Vec::new())).map_err(|error| error.to_string()),
        "zip" => zip::v2_0::any::serialize_bytes(&snapshot).map(|bytes| (bytes, "application/zip", Vec::new())).map_err(|error| error.to_string()),
        other => Err(format!("unknown export format: {other}")),
    }
}

/// 📤 Resolves the publication for one document without touching any emission lane — the one place
/// the budget decision lives, so no two routes can disagree about it.
pub fn puzzle5d_export_publication(document: &Puzzle5dDocument, format: &str, locale: &str) -> Result<Puzzle5dExportPublication, Fault> {
    let json_filename = puzzle5d_export_filename(document);
    if format == "json" {
        let data = puzzle5d_export_json(document);
        if data.len() <= puzzle5d_export_inline_budget_bytes() {
            return Ok(Puzzle5dExportPublication::Inline(vec![puzzle5d_export_inline_effect(json_filename, data)]));
        }
        let budget = puzzle5d_export_segmented_budget_bytes()?;
        if data.len() > budget {
            return Ok(Puzzle5dExportPublication::Refused(puzzle5d_export_refusal(&json_filename, data.len(), budget)));
        }
        return puzzle5d_export_segmented(json_filename, &data).map(Puzzle5dExportPublication::Segmented);
    }
    let filename = format!("{}.{format}", json_filename.trim_end_matches(".json"));
    let (bytes, media_type, losses) = match puzzle5d_export_bytes(document, format) {
        Ok(exported) => exported,
        Err(message) => return Ok(Puzzle5dExportPublication::Failed(format!("{filename}: {message}"))),
    };
    let notice = language(locale).and_then(|language| loss_notice(&losses, 0, language));
    if bytes.len() <= puzzle5d_export_inline_budget_bytes() {
        let mut effects = vec![Effect::DownloadMediaExport { filename, mime_type: media_type.into(), data: base64_standard_encode(&bytes), encoding: Some("base64".into()) }];
        effects.extend(notice.map(|message| Effect::Notify { message }));
        return Ok(Puzzle5dExportPublication::Inline(effects));
    }
    if bytes.len() > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
        return Ok(Puzzle5dExportPublication::Refused(puzzle5d_export_refusal(&filename, bytes.len(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES)));
    }
    download(filename, media_type, &bytes, notice).map(Puzzle5dExportPublication::Segmented)
}
