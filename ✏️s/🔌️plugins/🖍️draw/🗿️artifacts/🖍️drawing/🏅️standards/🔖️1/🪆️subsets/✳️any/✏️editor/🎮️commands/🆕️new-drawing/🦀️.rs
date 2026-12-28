//! 🆕️ Drawing play app commands — `new-drawing` and `new-drawing-answer`. A new drawing is an artifact of its own, created
//! and kept by the host (`os.artifact.request`, a `create` write) and then opened, so the present drawing keeps its own
//! document and event log untouched.
//! @see ./🧬️schema/🔣️.json
//! @see 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗿️artifact-access/🧬️schema/🔣️.json

use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_geometry::artboards::{ARTBOARD_EDGE_MINIMUM, ARTBOARD_PRESETS};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

const DIALOG: &str = "newDrawing";
const ANSWER_ACTION: &str = "newDrawingAnswer";
const OPEN_ACTION: &str = "os.open-kept-document";
const TOPIC: &str = "os.artifact.request";
const KIND: &str = "s.draw.drawing";
const EDGE_MAXIMUM: f64 = 1_000_000.0;
const NAME_MAXIMUM_BYTES: usize = 256;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "new-drawing")]
pub struct NewDrawing {
    pub preset: String,
    pub width: f64,
    pub height: f64,
    pub name: String,
}

/// 📬️ The host's answer: the write's rows as JSON text, or the refusal code.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "new-drawing-answer")]
pub struct NewDrawingAnswer {
    pub ok: bool,
    pub value: String,
    pub code: String,
}

/// 📨️ The one `create` write for the typed size and name, `None` when the dialog has to ask first.
pub fn request(payload: &NewDrawing, mutation_id: &str) -> Result<Option<DslValue>, &'static str> {
    if payload.preset.is_empty() {
        return Ok(None);
    }
    let (width, height) = match ARTBOARD_PRESETS.iter().find(|preset| preset.id == payload.preset) {
        Some(preset) => (preset.width, preset.height),
        None if payload.preset == "custom" => (payload.width, payload.height),
        None => return Err("drawing.new.size-invalid"),
    };
    if ![width, height].iter().all(|edge| (ARTBOARD_EDGE_MINIMUM..=EDGE_MAXIMUM).contains(edge)) {
        return Err("drawing.new.size-invalid");
    }
    let name = match payload.name.trim() {
        "" => format!("{width} × {height}"),
        name if name.len() <= NAME_MAXIMUM_BYTES && !name.chars().any(char::is_control) => name.to_string(),
        _ => return Err("drawing.new.name-invalid"),
    };
    let text = |value: &str| DslValue::String(value.into());
    let size = DslValue::object([("width".to_string(), DslValue::float(width)), ("height".to_string(), DslValue::float(height))]);
    let write = DslValue::object([
        ("op".to_string(), text("create")),
        ("mutationId".to_string(), text(mutation_id)),
        ("kind".to_string(), text(KIND)),
        ("name".to_string(), text(&name)),
        ("inputs".to_string(), DslValue::object([("artboard".to_string(), size)])),
    ]);
    Ok(Some(DslValue::object([
        ("requestId".to_string(), text(mutation_id)),
        ("responseAction".to_string(), text(ANSWER_ACTION)),
        ("op".to_string(), text("write")),
        ("writes".to_string(), DslValue::Array(vec![write])),
    ])))
}

/// 📂️ The kept document to open, or the notice to show.
pub fn created(payload: &NewDrawingAnswer) -> Result<String, &'static str> {
    if !payload.ok {
        return Err(if matches!(payload.code.as_str(), "unavailable" | "capability") { "drawing.new.not-available" } else { "drawing.new.failed" });
    }
    let rows = from_json_str::<DslValue>(&payload.value, JsonMemberPolicy::Reject).map_err(|_| "drawing.new.failed")?;
    let row = rows.as_array().and_then(<[DslValue]>::first).ok_or("drawing.new.failed")?;
    if row.get("code").and_then(DslValue::as_str) == Some("cancelled") {
        return Err("drawing.new.cancelled");
    }
    if row.get("code").is_some() {
        return Err(if row.get("reason").and_then(DslValue::as_str) == Some("no-data-folder") { "drawing.new.no-data-folder" } else { "drawing.new.failed" });
    }
    row.get("artifactId").and_then(DslValue::as_str).map(str::to_string).ok_or("drawing.new.failed")
}

pub fn create_handle(payload: &NewDrawing, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let operation = doc.operation()?;
    let mutation_id = format!("new-drawing:{}:{}:{}:{}", operation.authoring_seed, operation.app_instance_id, operation.operation_id, operation.generation);
    let effect = match request(payload, &mutation_id).map_err(Fault::from)? {
        None => Effect::OpenDialog { req: semio_plugin::RequestId(operation.operation_id), dialog_id: DIALOG.into(), args: None },
        Some(request) => Effect::PublishEvent { topic: TOPIC.into(), payload: to_json_string(&request).into_bytes() },
    };
    Ok(Emit::effect(effect))
}

pub fn answer_handle(payload: &NewDrawingAnswer, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let document_id = created(payload).map_err(Fault::from)?;
    let args = DslValue::object([("documentId".to_string(), DslValue::String(document_id))]);
    Ok(Emit::effect(Effect::ReplayShellCommand { action_id: OPEN_ACTION.into(), args: Some(args) }))
}

/// 🆕️ The command table's module of `newDrawing`.
pub mod new_drawing {
    pub use super::{create_handle as handle, NewDrawing};
}

/// 📬️ The command table's module of `newDrawingAnswer`.
pub mod new_drawing_answer {
    pub use super::{answer_handle as handle, NewDrawingAnswer};
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
