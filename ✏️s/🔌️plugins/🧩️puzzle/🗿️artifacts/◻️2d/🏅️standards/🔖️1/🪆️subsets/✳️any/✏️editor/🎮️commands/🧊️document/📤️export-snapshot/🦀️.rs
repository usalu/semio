//! 📤 Downloads the live snapshot as round-trippable JSON.

use crate::retained_command::PUZZLE_COMMAND_OUTPUT_BYTES;
use semio_plugin::app::ArtifactDownloadOutput;
use semio_plugin::app::ArtifactOutputChunks;
use semio_plugin::kernel::Effect;
use semio_plugin::Fault;
use semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES;
use semio_framework_pack_json::Value;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_puzzle_2d_text_inverse::standards::v1::subsets::any::io::export::serializers::artifacts as writers;

/// 📤 The download filename for one export: the document's own manifest id (`concrete-forest.json`,
/// `nakagin.json`), or the app-generic `puzzle-2d.json` for a document that came from no example.
pub fn puzzle2d_export_filename(snapshot: &Value) -> String {
    puzzle2d_file_name(snapshot.get("meta").and_then(|meta| meta.get("manifestId")).and_then(Value::as_str), "json")
}

fn puzzle2d_file_name(manifest_id: Option<&str>, extension: &str) -> String {
    format!("{}.{extension}", manifest_id.filter(|id| !id.is_empty()).unwrap_or("puzzle-2d"))
}

/// 📏️ Largest export payload that may ride INLINE inside one `Effect::DownloadMediaExport` — the guest's
/// own per-request contiguous ceiling (one wasm page); above it the payload goes through the framework's
/// segmented-download lane (Nakagin's snapshot is ~94 KiB).
pub const fn puzzle2d_export_inline_budget_bytes() -> usize {
    GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES
}

/// 📤 The exported bytes of one snapshot — the same projection `importSnapshot` round-trips.
pub fn puzzle2d_export_json(snapshot: &Value) -> String {
    snapshot.to_string()
}

pub fn puzzle2d_export_inline_effect(filename: String, data: String) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: "application/json".into(), data, encoding: Some("utf-8".into()) }
}

/// 📏️ Largest export ONE segmented download may carry: this command's declared contract output budget.
pub fn puzzle2d_export_segmented_budget_bytes() -> Result<usize, Fault> {
    ArtifactOutputChunks::admit_maximum(PUZZLE_COMMAND_OUTPUT_BYTES)
}

/// 📤 The same download as a SEGMENTED output, sliced into the wire's own chunk pages and sealed.
pub fn puzzle2d_export_segmented(filename: String, data: &str) -> Result<ArtifactDownloadOutput, Fault> {
    puzzle2d_export_chunks(filename, "application/json", data.as_bytes())
}

fn puzzle2d_export_chunks(filename: String, mime: &str, data: &[u8]) -> Result<ArtifactDownloadOutput, Fault> {
    let budget = puzzle2d_export_segmented_budget_bytes()?;
    if data.len() > budget {
        return Err(Fault::from("puzzle2d-export-exceeds-declared-output-budget"));
    }
    let chunks = ArtifactOutputChunks::new(budget);
    for page in data.chunks(ArtifactOutputChunks::CHUNK_BYTES) {
        chunks.push(page.to_vec())?;
    }
    chunks.seal()?;
    ArtifactDownloadOutput::new(filename, mime, Some("identity".into()), chunks)
}

pub fn puzzle2d_export_refusal(filename: &str, bytes: usize, budget: usize) -> String {
    format!("{filename} is {bytes} B, over the {budget} B one export may stream — export fewer nodes")
}

/// 📤 What one `exportSnapshot` publishes: inline under one wire page, segmented above it, a NOTICE above
/// what one segmented download may carry.
pub enum Puzzle2dExportPublication {
    Inline(Effect),
    Segmented(ArtifactDownloadOutput),
    Refused(String),
}

pub fn puzzle2d_export_publication(snapshot: &Value) -> Result<Puzzle2dExportPublication, Fault> {
    let filename = puzzle2d_export_filename(snapshot);
    let data = puzzle2d_export_json(snapshot);
    if data.len() <= puzzle2d_export_inline_budget_bytes() {
        return Ok(Puzzle2dExportPublication::Inline(puzzle2d_export_inline_effect(filename, data)));
    }
    let budget = puzzle2d_export_segmented_budget_bytes()?;
    if data.len() > budget {
        return Ok(Puzzle2dExportPublication::Refused(puzzle2d_export_refusal(&filename, data.len(), budget)));
    }
    puzzle2d_export_segmented(filename, &data).map(Puzzle2dExportPublication::Segmented)
}

/// 🖼️ Every format besides JSON the board is exported as, with its media type.
pub const PUZZLE2D_EXPORT_FORMATS: [(&str, &str); 6] = [("svg", "image/svg+xml"), ("dxf", "image/vnd.dxf"), ("dwg", "application/acad"), ("pdf", "application/pdf"), ("png", "image/png"), ("txt", "text/plain")];

/// 📤 One board written in `format`: the publication, and the notices of what the format does not hold.
pub fn puzzle2d_export_board(snapshot: &crate::Puzzle2dSnapshot, format: &str) -> Result<(Puzzle2dExportPublication, Vec<Notice>), Fault> {
    let (extension, mime) = PUZZLE2D_EXPORT_FORMATS.into_iter().find(|(id, _)| *id == format).ok_or_else(|| Fault::from(format!("puzzle2d-export-unknown-format {format}")))?;
    let written = match extension {
        "svg" => writers::svg::v1_1::any::serialize_reporting(snapshot),
        "dxf" => writers::dxf::v_r12::any::serialize_reporting(snapshot),
        "dwg" => writers::dwg::v_ac1024::any::serialize_reporting(snapshot),
        "pdf" => writers::pdf::v1_4::any::serialize_reporting(snapshot),
        "png" => writers::png::v1_2::any::serialize_reporting(snapshot),
        _ => writers::txt::v_utf_8::any::serialize_bytes(snapshot).map(Noticed::plain),
    }
    .map_err(|error| Fault::from(error.to_string()))?;
    let manifest_id = snapshot.meta.manifest_id.as_ref().map(|id| id.to_string_owner());
    let filename = puzzle2d_file_name(manifest_id.as_deref(), extension);
    let budget = puzzle2d_export_segmented_budget_bytes()?;
    if written.value.len() > budget {
        return Ok((Puzzle2dExportPublication::Refused(puzzle2d_export_refusal(&filename, written.value.len(), budget)), written.notices));
    }
    let (data, encoding) = match String::from_utf8(written.value) {
        Ok(text) => (text, "utf-8"),
        Err(bytes) => (base64_codec::base64_standard_encode(bytes.as_bytes()), "base64"),
    };
    let publication = if data.len() <= puzzle2d_export_inline_budget_bytes() {
        Puzzle2dExportPublication::Inline(Effect::DownloadMediaExport { filename, mime_type: mime.into(), data, encoding: Some(encoding.into()) })
    } else if encoding == "utf-8" {
        Puzzle2dExportPublication::Segmented(puzzle2d_export_chunks(filename, mime, data.as_bytes())?)
    } else {
        let bytes = base64_codec::base64_standard_decode(data.as_bytes()).map_err(|error| Fault::from(error.to_string()))?;
        Puzzle2dExportPublication::Segmented(puzzle2d_export_chunks(filename, mime, &bytes)?)
    };
    Ok((publication, written.notices))
}
