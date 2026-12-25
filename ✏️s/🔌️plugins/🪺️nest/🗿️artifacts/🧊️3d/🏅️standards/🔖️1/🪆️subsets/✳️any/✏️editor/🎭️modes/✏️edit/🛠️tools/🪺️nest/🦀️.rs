//! 🪺️ The nest tool: the run definition, its start effect, the preview a run publishes and the builders the editor
//! forwards to. The session and view are free of the framework's job protocol; [`job`] adapts them to it.

#[path = "🧠️session/🦀️.rs"]
pub mod session;
#[path = "👁️view/🦀️.rs"]
pub mod view;
#[path = "🏃️job/🦀️.rs"]
pub mod job;

use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunTraceKind};
use semio_plugin::{ArtifactApp, Fault, ToolDefinition, ToolRunJob, ToolRunJobPurpose, ToolRunJobRequest, ToolRunRetargetableJob};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::Nest3dMutation;
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::Nest3dSnapshot;
use semio_ui_locale::LocalizedLabel;
pub use view::{Nest3dCargoView, Nest3dRunView};

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "nest";
/// 🏃️ The job kind that constructs and improves a layout.
pub const RUN_JOB_KIND: &str = "s.nest.nest3d.nest.run";
/// 🔁️ The job kind that checks a preview against a newer document.
pub const REVALIDATE_JOB_KIND: &str = "s.nest.nest3d.nest.revalidate";
/// 🧾️ The JSON schema of the preview payload.
pub const TICK_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 📶️ The run stages in order: `(id, English, German)`.
pub const STAGES: [(&str, &str, &str); 3] = [("construct", "Constructing", "Aufbauen"), ("improve", "Improving", "Verbessern"), ("compress", "Compressing", "Verdichten")];
/// 🔢️ The run counters: `(id, English, German)`.
pub const COUNTERS: [(&str, &str, &str); 5] = [("placed", "Placed", "Platziert"), ("unplaced", "Unplaced", "Nicht platziert"), ("utilisation", "Fill rate (%)", "Füllgrad (%)"), ("containers", "Containers used", "Belegte Behälter"), ("iterations", "Iterations", "Iterationen")];

/// 🧱️ The toolbar entry with its run, previewed in `window`.
pub fn definition(window: &str) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(window)), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Nest", "Verschachteln"), "play")) }
}

/// ⏯️ A mutating run: document edits are revalidated and changed settings resume it.
pub fn run_definition(window: &str) -> ToolRunDefinition {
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
        windows: vec![window.into()],
        member: None,
    }
}

/// ▶️ The effect that starts a run in a window.
pub fn start_effect(window_id: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: semio_framework_tool_run::TOOL_RUN_START_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID: TOOL_ID, semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID: window_id})),
        delay_ms: 0,
    }
}

/// 👁️ The preview of the nest run a window shows, once a whole payload has arrived.
pub fn run_view(run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<Nest3dRunView> {
    let run = run.filter(|run| run.tool_id == TOOL_ID)?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut run.payload?.reader()?, &mut text).ok()?;
    semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 🏃️ The resident run job; the framework retargets it on edits instead of restarting it.
pub fn build_retargetable_tool_run_job<A>(request: ToolRunJobRequest<'_, A>) -> Result<Option<Box<dyn ToolRunRetargetableJob<A::Config, Nest3dSnapshot, Nest3dMutation>>>, Fault>
where
    A: ArtifactApp<Snapshot = Nest3dSnapshot, Mutation = Nest3dMutation>,
    A::Config: Send + Sync + 'static,
{
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    Ok(Some(Box::new(job::Nest3dNestRunJob::new(request.identity, request.snapshot, request.port, request.provisional))))
}

/// 🔍️ The job that checks the published layout against the committed head before it is accepted.
pub fn build_tool_run_job<A>(request: ToolRunJobRequest<'_, A>) -> Result<Option<ToolRunJob>, Fault>
where
    A: ArtifactApp<Snapshot = Nest3dSnapshot, Mutation = Nest3dMutation>,
{
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Revalidate {
        return Ok(None);
    }
    Ok(Some(Box::new(job::Nest3dNestRevalidateJob::new(request.identity, request.snapshot, request.provisional))))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
