//! 📤 Downloads the live scene_snapshot as round-trippable JSON.

use {semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_projection_value, semio_s_artifact_puzzle_3d_editor_session::Puzzle3dActionCtx, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dSceneSnapshot};
use semio_s_plugin_puzzle_retained::PUZZLE_COMMAND_OUTPUT_BYTES;
use semio_framework_io_base64::base64_standard_encode;
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_plugin_puzzle_assembly::delivery::{download, language, loss_notice};
use semio_s_plugin_puzzle_assembly::{AssemblyFormat, Loss};
use semio_framework_pack_json::Value;
use semio_framework_pack_json::to_json_string;
use semio_plugin::app::ArtifactDownloadOutput;
use semio_plugin::app::ArtifactOutputChunks;
use semio_plugin::kernel::Effect;
use semio_plugin::Fault;
use semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES;

/// 📤 The download filename for one export: the active example's own id — `concrete-forest.json`,
/// `nakagin-capsule-tower.json` — so exporting two different examples never lands as two files with
/// one name. A document that came from no example (blank, or already imported from elsewhere) keeps
/// the app-generic `puzzle-3d.json`.
pub fn puzzle3d_export_filename(active_example_id: &str) -> String {
    if active_example_id.is_empty() {
        return "puzzle-3d.json".into();
    }
    format!("{active_example_id}.json")
}

/// 📏️ Largest export payload that may ride INLINE inside one `Effect::DownloadMediaExport`.
///
/// 🧊️ Derived, never a literal: it is the guest's own per-request contiguous ceiling
/// ([`GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`], one wasm page — `🧮️memory/🦀️.rs`'s own docstring:
/// "Largest CONTIGUOUS block a routine, per-command or per-turn guest path may request"). An inline
/// effect payload is exactly such a per-command block, and the measured pair sits astride this line:
/// Concrete Forest's 7 542 B export downloads, Nakagin Capsule Tower's 145 714 B export leaves the
/// guest (`performInvocation settled … "effects":1`) and reaches no file
/// (`📓️2026-09-12-wave-B36-full-run-bisect-2.md` §5). Above it the payload goes through the
/// framework's segmented-download lane instead, which is what that lane exists for.
pub const fn puzzle3d_export_inline_budget_bytes() -> usize {
    GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES
}

/// 📤 The exported bytes of one scene_snapshot — the same projection `importSnapshot` round-trips.
pub fn puzzle3d_export_json(scene_snapshot: &Puzzle3dSceneSnapshot) -> String {
    to_json_string(&puzzle3d_projection_value(semio_framework_value::ToValue::to_value(scene_snapshot)))
}

/// 📤 One inline host download. Only legal at or under [`puzzle3d_export_inline_budget_bytes`].
pub fn puzzle3d_export_inline_effect(filename: String, data: String) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: "application/json".into(), data, encoding: Some("utf-8".into()) }
}

/// 📤 The same download as a SEGMENTED output: the payload sliced into the wire's own
/// [`ArtifactOutputChunks::CHUNK_BYTES`] pages and sealed, so the host drains it one bounded chunk per
/// awaited turn (`📤️SegmentedDownload/🟦️.ts` `drainSegmentedMediaExport`) instead of receiving the whole
/// JSON as one inline effect field.
///
/// 🧾️ `identity` encoding, not `base64`: the payload is UTF-8 JSON, and the drain writes identity chunks
/// straight through. The cap is this command's OWN declared contract output budget
/// ([`PUZZLE_COMMAND_OUTPUT_BYTES`]) — a scene_snapshot larger than what the tool declared it may produce must
/// fault here, in the producer, rather than be silently truncated on the wire.
pub fn puzzle3d_export_segmented(filename: String, data: &str) -> Result<ArtifactDownloadOutput, Fault> {
    let budget = puzzle3d_export_segmented_budget_bytes()?;
    if data.len() > budget {
        return Err(Fault::from("puzzle3d-export-exceeds-declared-output-budget"));
    }
    let chunks = ArtifactOutputChunks::new(budget);
    for page in data.as_bytes().chunks(ArtifactOutputChunks::CHUNK_BYTES) {
        chunks.push(page.to_vec())?;
    }
    chunks.seal()?;
    ArtifactDownloadOutput::new(filename, "application/json", Some("identity".into()), chunks)
}

/// 📏️ Largest export ONE segmented download may carry: this command's declared contract output budget
/// ([`PUZZLE_COMMAND_OUTPUT_BYTES`]), itself admitted against the framework's end-to-end segmented cap
/// ([`ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES`]) — so the budget a payload is measured against is the
/// SAME number the shard worker and the host drain enforce, and an app can never declare a download
/// larger than the wire admits.
pub fn puzzle3d_export_segmented_budget_bytes() -> Result<usize, Fault> {
    ArtifactOutputChunks::admit_maximum(PUZZLE_COMMAND_OUTPUT_BYTES)
}

/// 📤 The one refusal both arms give for an export above [`puzzle3d_export_segmented_budget_bytes`].
///
/// 🧾️ A NOTICE, never a fault: a download that cannot be carried is an answer the user must read, and a
/// producer fault on this path surfaces as a dead job (or, before wave B43, as a shard-worker fault that
/// took the whole actor with it).
pub fn puzzle3d_export_refusal(filename: &str, bytes: usize, budget: usize) -> String {
    format!("{filename} is {bytes} B, over the {budget} B one export may stream — export fewer objects")
}

/// 📤 What one `exportSnapshot` publishes: inline effects for a payload that fits one wire page, the segmented output for
/// anything larger, and a NOTICE for a payload above what one segmented download may carry.
pub enum Puzzle3dExportPublication {
    Inline(Vec<Effect>),
    Segmented(ArtifactDownloadOutput),
    Refused(String),
}

/// 🗂️ The format an `exportSnapshot` call asks for; `json` when it names none.
pub fn puzzle3d_export_format(args: Option<&Value>) -> String {
    args.and_then(|value| value.get("format")).and_then(Value::as_str).filter(|format| !format.is_empty()).unwrap_or("json").to_ascii_lowercase()
}

/// 📤 Resolves the publication of one document in `format` — the one place the budget decision lives.
/// An inline publication names the losses in a notification, a segmented one on its download.
pub fn puzzle3d_export_publication(document: &Puzzle3dSnapshot, scene_snapshot: &Puzzle3dSceneSnapshot, active_example_id: &str, format: &str, locale: &str) -> Result<Puzzle3dExportPublication, Fault> {
    let filename = puzzle3d_export_filename(active_example_id);
    if format == "json" {
        let data = puzzle3d_export_json(scene_snapshot);
        if data.len() <= puzzle3d_export_inline_budget_bytes() {
            return Ok(Puzzle3dExportPublication::Inline(vec![puzzle3d_export_inline_effect(filename, data)]));
        }
        let budget = puzzle3d_export_segmented_budget_bytes()?;
        if data.len() > budget {
            return Ok(Puzzle3dExportPublication::Refused(puzzle3d_export_refusal(&filename, data.len(), budget)));
        }
        return puzzle3d_export_segmented(filename, &data).map(Puzzle3dExportPublication::Segmented);
    }
    let filename = format!("{}.{format}", filename.trim_end_matches(".json"));
    let (bytes, media_type, losses) = match puzzle3d_export_bytes(document, format) {
        Ok(file) => file,
        Err(message) => return Ok(Puzzle3dExportPublication::Refused(format!("{filename}: {message}"))),
    };
    let notice = language(locale).and_then(|language| loss_notice(&losses, if AssemblyFormat::from_extension(format).is_some() { document.target_volumes.len() + document.references.len() } else { 0 }, language));
    if bytes.len().div_ceil(3) * 4 <= puzzle3d_export_inline_budget_bytes() {
        let mut effects = vec![Effect::DownloadMediaExport { filename, mime_type: media_type.into(), data: base64_standard_encode(&bytes), encoding: Some("base64".into()) }];
        effects.extend(notice.map(|message| Effect::Notify { message }));
        return Ok(Puzzle3dExportPublication::Inline(effects));
    }
    if bytes.len() > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
        return Ok(Puzzle3dExportPublication::Refused(puzzle3d_export_refusal(&filename, bytes.len(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES)));
    }
    download(filename, media_type, &bytes, notice).map(Puzzle3dExportPublication::Segmented)
}

/// 📤 The bytes, media type and losses of one non-JSON format, through the artifact's own export leaves.
pub fn puzzle3d_export_bytes(document: &Puzzle3dSnapshot, format: &str) -> Result<(Vec<u8>, &'static str, Vec<Loss>), String> {
    use semio_s_artifact_puzzle_3d_io::export::serializers::artifacts::{gltf::v2_0::any as gltf, obj::v3_0::any as obj, ply::v1_0::any as ply, png::v1_2::any as png, stl::v_ascii::any as stl, txt::v_utf_8::any as txt, zip::v2_0::any as zip};
    let file = match format {
        "glb" => gltf::serialize_bytes(document),
        "gltf" => gltf::serialize_document(document),
        "obj" => obj::serialize_bytes(document),
        "stl" => stl::serialize_bytes(document),
        "ply" => ply::serialize_bytes(document),
        "png" => png::serialize_bytes(document),
        "txt" => return txt::serialize_bytes(document).map(|bytes| (bytes, "text/plain", Vec::new())).map_err(|error| error.to_string()),
        "zip" => return zip::serialize_bytes(document).map(|bytes| (bytes, "application/zip", Vec::new())).map_err(|error| error.to_string()),
        other => return Err(format!("unknown export format {other}")),
    }?;
    let media_type = AssemblyFormat::from_extension(format).map_or("application/octet-stream", AssemblyFormat::media_type);
    Ok((file.bytes, media_type, file.losses))
}

/// 📤 Emits a host download of the current scene_snapshot JSON.
///
/// 🧾️ This is the LEFTOVER (non-interactive) arm, which owns no typed-operation completion authority and
/// therefore cannot publish a segmented output: it pushes the inline effect and, above the budget, a
/// notice naming the lane the interactive route takes instead — silence is the one answer a download must
/// never give.
pub fn export_snapshot(ctx: &mut Puzzle3dActionCtx<'_>) {
    let filename = puzzle3d_export_filename(&ctx.scene.runtime.active_example_id);
    let data = puzzle3d_export_json(&ctx.scene.scene_snapshot);
    if data.len() > puzzle3d_export_inline_budget_bytes() {
        let message = match puzzle3d_export_segmented_budget_bytes() {
            Ok(budget) if data.len() > budget => puzzle3d_export_refusal(&filename, data.len(), budget),
            _ => format!("{filename} is {} B, over the inline download budget of {} B — export it through the window action, which streams it", data.len(), puzzle3d_export_inline_budget_bytes()),
        };
        ctx.effects.push(Effect::Notify { message });
        return;
    }
    ctx.effects.push(puzzle3d_export_inline_effect(filename, data));
}
