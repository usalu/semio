//! 🪺️ The nest tool as the editor knows it: the run definition, its start effect and the preview a run publishes. The run job itself is installed behind [`build_retargetable_tool_run_job`].

#[path = "🏃️job/🦀️.rs"]
pub mod job;
#[path = "🧠️session/🦀️.rs"]
pub mod session;

use crate::editor::nest2d::config::Nest2dConfig;
use crate::editor::nest2d::modes::edit::windows;
use crate::editor::nest2d::Nest2dEditor;
use crate::inferences::Nest2dViolation;
use crate::schema::snapshot::Nest2dInstanceKey;
use crate::{Nest2dMutation, Nest2dPlacement, Nest2dSnapshot};
use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunState, ToolRunTraceKind};
use semio_plugin::{ArtifactApp, EditorApp, Fault, ToolDefinition, ToolRunJob, ToolRunJobPurpose, ToolRunJobRequest, ToolRunRetargetableJob};
use semio_ui_locale::LocalizedLabel;

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "nest";
/// 🏃️ The job kind that constructs and improves a layout.
pub const RUN_JOB_KIND: &str = "s.nest.nest2d.nest.run";
/// 🔁️ The job kind that checks a preview against a newer document.
pub const REVALIDATE_JOB_KIND: &str = "s.nest.nest2d.nest.revalidate";
/// 📶️ The run stages in order: `(id, English, German)`.
pub const STAGES: [(&str, &str, &str); 3] = [("construct", "Constructing", "Aufbauen"), ("improve", "Improving", "Verbessern"), ("compress", "Compressing", "Verdichten")];
/// 🔢️ The run counters: `(id, English, German)`.
pub const COUNTERS: [(&str, &str, &str); 4] = [("placed", "Placed", "Platziert"), ("unplaced", "Unplaced", "Nicht platziert"), ("utilisation", "Utilisation (%)", "Auslastung (%)"), ("iterations", "Iterations", "Iterationen")];

/// 🏃️ The resident, retargetable job a run installs.
pub type RunJob = dyn ToolRunRetargetableJob<Nest2dConfig, Nest2dSnapshot, Nest2dMutation>;

/// 🧱️ The toolbar entry with its run.
pub fn definition() -> ToolDefinition {
    ToolDefinition { run: Some(run_definition()), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Nest", "Verschachteln"), "play")) }
}

/// ⏯️ A mutating run: document edits are revalidated and changed settings resume it.
pub fn run_definition() -> ToolRunDefinition {
    ToolRunDefinition {
        receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: true,
        rebase: ToolRunRebasePolicy::Revalidate,
        reconfigure: ToolRunReconfigurePolicy::Resume,
        unit: LocalizedLabel::native("work units", "Arbeitseinheiten"),
        stages: STAGES.iter().map(|(id, en, de)| ToolRunStageDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de) }).collect(),
        counters: COUNTERS.iter().map(|(id, en, de)| ToolRunCounterDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de) }).collect(),
        reasons: Vec::new(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: Some(JobKindId::new(REVALIDATE_JOB_KIND)),
        settings: ToolRunSettingsReads::default(),
        windows: [windows::layout::WINDOW, windows::parts::WINDOW, windows::stock::WINDOW, windows::report::WINDOW].map(String::from).to_vec(),
        member: None,
    }
}

/// ▶️ The effect that starts a run in a window.
pub fn start_effect(window_id: &str) -> semio_framework::kernel::Effect {
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: semio_framework_tool_run::TOOL_RUN_START_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID: TOOL_ID, semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID: window_id})),
        delay_ms: 0,
    }
}

/// 👁️ What a run publishes per tick as camelCase JSON: the layout being worked on and the best one so far. Amendments keep it valid, so it is not tied to the base revision.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dRunView {
    pub phase: String,
    pub live: Vec<Nest2dPlacement>,
    pub best: Vec<Nest2dPlacement>,
    pub placed: u32,
    pub unplaced: u32,
    pub utilisation: f64,
    pub iterations: u64,
    pub history: Vec<f64>,
    pub used_stock: u32,
    pub used_length: f64,
    pub work_units: u64,
    pub unplaced_keys: Vec<Nest2dInstanceKey>,
    pub overlapping: Vec<Nest2dInstanceKey>,
    pub conflicts: Vec<Nest2dViolation>,
    pub refusal: Option<String>,
}

/// 👁️ The preview of the nest run shown by a window, if one is running or finished and not yet dismissed.
pub fn run_view(run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<Nest2dRunView> {
    let run = run.filter(|run| run.tool_id == TOOL_ID && run.state != ToolRunState::Finalized)?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut run.payload?.reader()?, &mut text).ok()?;
    semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 🏃️ The resident run job of the nest tool; the framework retargets it on edits instead of restarting it.
pub fn build_retargetable_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Nest2dEditor>>) -> Result<Option<Box<dyn ToolRunRetargetableJob<<EditorApp<Nest2dEditor> as ArtifactApp>::Config, Nest2dSnapshot, Nest2dMutation>>>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    Ok(Some(Box::new(job::Nest2dNestRunJob::new(request.identity, request.snapshot, request.port, request.provisional))))
}

/// 🔍️ The job that checks the published layout against the committed head before it is accepted.
pub fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Nest2dEditor>>) -> Result<Option<ToolRunJob>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Revalidate {
        return Ok(None);
    }
    Ok(Some(Box::new(job::Nest2dNestRevalidateJob::new(request.identity, request.snapshot, request.provisional))))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
