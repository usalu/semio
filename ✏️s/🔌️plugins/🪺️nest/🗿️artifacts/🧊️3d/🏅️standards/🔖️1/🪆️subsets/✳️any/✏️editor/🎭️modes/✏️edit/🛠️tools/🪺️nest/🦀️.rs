//! 🪺️ The nest tool: the run definition, its start effect, the preview a run publishes and the builders the editor
//! forwards to. The session and view are free of the framework's job protocol; [`job`] adapts them to it.

#[path = "🧠️session/🦀️.rs"]
pub mod session;
#[path = "👁️view/🦀️.rs"]
pub mod view;
#[path = "🏃️job/🦀️.rs"]
pub mod job;

use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunState, ToolRunTraceKind, ToolRunVerdict};
use semio_plugin::{ArtifactApp, Fault, ToolDefinition, ToolRunJob, ToolRunJobPurpose, ToolRunJobRequest, ToolRunRetargetableJob};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::Nest3dMutation;
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::Nest3dSnapshot;
use semio_ui_locale::LocalizedLabel;
pub use view::{Nest3dCargoView, Nest3dHeldBoxVolume, Nest3dRunView, Nest3dVolumeMeasurement, Nest3dWaitingDrag};

/// 🛠️ The tool id.
pub const TOOL_ID: &str = "nest";
/// 🎯️ The automatically committed progressive fill run.
pub const FILL_TOOL_ID: &str = "fill-volume";
const FILL_JOB_KIND: &str = "s.nest.nest3d.fill-volume.run";
const FILL_REVALIDATE_JOB_KIND: &str = "s.nest.nest3d.fill-volume.revalidate";
/// 🏃️ The job kind that constructs and improves a layout.
pub const RUN_JOB_KIND: &str = "s.nest.nest3d.nest.run";
/// 🔁️ The job kind that checks a preview against a newer document.
pub const REVALIDATE_JOB_KIND: &str = "s.nest.nest3d.nest.revalidate";
/// 🚫️ A single layout row exceeds the publication operation limit.
pub const REASON_LAYOUT_TOO_LARGE: u16 = 0;
#[path = "🚨️reasons/🦀️.rs"]
mod reasons;
pub use reasons::{REASON_PART_MESH_UNAVAILABLE, REASON_TARGET_MESH_UNAVAILABLE};
/// 🧮️ The solver cannot admit the authored instance count.
pub const REASON_TOO_MANY_INSTANCES: u16 = 3;
/// 🧾️ The JSON schema of the preview payload.
pub const TICK_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 📶️ The run stages in order: `(id, English, German)`.
pub const STAGES: [(&str, &str, &str); 4] = [("prepare", "Preparing solver", "Solver wird vorbereitet"), ("construct", "Constructing", "Aufbauen"), ("improve", "Improving", "Verbessern"), ("compress", "Compressing", "Verdichten")];
/// 🔢️ The run counters: `(id, English, German)`.
pub const COUNTERS: [(&str, &str, &str); 5] = [("placed", "Placed", "Platziert"), ("unplaced", "Unplaced", "Nicht platziert"), ("utilisation", "Fill rate (%)", "Füllgrad (%)"), ("containers", "Containers used", "Belegte Behälter"), ("iterations", "Iterations", "Iterationen")];

/// 🧱️ The toolbar entry and the windows that receive its preview.
pub fn definition(windows: &[&str]) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(windows)), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Nest", "Verschachteln"), "play")) }
}

/// 🎯️ Progressive fill with automatic guarded publication.
pub fn fill_definition(windows: &[&str]) -> ToolDefinition {
    let run = ToolRunDefinition { run_job: JobKindId::new(FILL_JOB_KIND), revalidate_job: Some(JobKindId::new(FILL_REVALIDATE_JOB_KIND)), finalization: semio_framework_tool_run::ToolRunFinalization::Automatic, ..run_definition(windows) };
    ToolDefinition { run: Some(run), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(FILL_TOOL_ID, LocalizedLabel::native("Fill Remaining", "Übrige Stücke platzieren"), "play")) }
}

/// ⏯️ A mutating run: document edits are revalidated and changed settings resume it.
pub fn run_definition(windows: &[&str]) -> ToolRunDefinition {
    ToolRunDefinition {
        receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: true,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Revalidate,
        reconfigure: ToolRunReconfigurePolicy::Resume,
        unit: LocalizedLabel::native("work units", "Arbeitseinheiten"),
        stages: STAGES.iter().map(|(id, en, de)| ToolRunStageDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de) }).collect(),
        counters: COUNTERS.iter().map(|(id, en, de)| ToolRunCounterDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de) }).collect(),
        reasons: vec![
            ToolRunReasonDefinition { code: REASON_LAYOUT_TOO_LARGE, id: "layout-operation-too-large".into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("A placement is too large to publish.", "Eine Platzierung ist zu groß zum Veröffentlichen.") },
            ToolRunReasonDefinition { code: REASON_TARGET_MESH_UNAVAILABLE, id: "target-mesh-unavailable".into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("Target {0} has a linked mesh that cannot be used. Load or correct the mesh to continue.", "Ziel {0} hat ein verknüpftes Netz, das nicht verwendet werden kann. Lade oder korrigiere das Netz, um fortzufahren.") },
            ToolRunReasonDefinition { code: REASON_TOO_MANY_INSTANCES, id: "too-many-instances".into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("Nesting supports at most 20,000 part copies and 20,000 container copies. Reduce the quantities and start again.", "Verschachteln unterstützt höchstens 20.000 Teilstücke und 20.000 Behälterkopien. Verringere die Anzahlen und starte erneut.") },
            ToolRunReasonDefinition { code: REASON_PART_MESH_UNAVAILABLE, id: "part-mesh-unavailable".into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("Part {0} has a linked mesh that cannot be used. Load or correct the mesh to continue.", "Teil {0} hat ein verknüpftes Netz, das nicht verwendet werden kann. Lade oder korrigiere das Netz, um fortzufahren.") },
        ],
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: Some(JobKindId::new(REVALIDATE_JOB_KIND)),
        settings: ToolRunSettingsReads::default(),
        windows: windows.iter().map(|window| (*window).into()).collect(),
        member: None,
    }
}

/// ▶️ The effect that starts a run in a window.
pub fn start_effect(window_id: &str) -> semio_plugin::Effect {
    start(window_id, TOOL_ID)
}

/// ▶️ Starts the progressive fill in the current window.
pub fn start_fill(window_id: &str) -> semio_plugin::Effect { start(window_id, FILL_TOOL_ID) }

fn start(window_id: &str, tool_id: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: semio_framework_tool_run::TOOL_RUN_START_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID: tool_id, semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID: window_id})),
        delay_ms: 0,
    }
}

/// 🏃️ The unfinished run in the current window, including before its first preview.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunKind { Nest, Fill }

/// 🔎️ Identifies an unfinished spatial run.
pub fn active_kind(run: Option<&semio_plugin::OriginalToolRunView<'_>>) -> Option<RunKind> {
    let run = run.filter(|run| !run.state.is_terminal())?;
    if run.tool_id == TOOL_ID { Some(RunKind::Nest) } else if run.tool_id == FILL_TOOL_ID { Some(RunKind::Fill) } else { None }
}

/// 👁️ The preview of the nest run a window shows, once a whole payload has arrived.
pub fn run_view(run: Option<semio_plugin::OriginalToolRunView<'_>>, revision: Option<[u8; 32]>) -> Option<Nest3dRunView> {
    let run = run.filter(|run| (run.tool_id == TOOL_ID || run.tool_id == FILL_TOOL_ID) && run.state != ToolRunState::Finalized)?;
    let payload = run.payload?;
    if !preview_source_matches(run.identity.id, payload.source_identity(), revision) { return None; }
    let mut text = String::new();
    std::io::Read::read_to_string(&mut payload.reader()?, &mut text).ok()?;
    let view: Nest3dRunView = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    preview_revision_matches(view.source_revision, revision).then_some(view)
}

fn preview_source_matches(id: semio_framework_tool_run::ToolRunId, source: semio_framework_tool_run::ToolRunIdentity, revision: Option<[u8; 32]>) -> bool {
    source.id == id && revision.is_none_or(|requested| source.base_revision == requested)
}

fn preview_revision_matches(source: Option<[u8; 32]>, current: Option<[u8; 32]>) -> bool {
    current.is_none() || source == current
}

/// 🧮️ The number of placed copies in the running preview, read without decoding its geometry.
pub fn preview_placed(run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<u64> {
    let run = run.filter(|run| (run.tool_id == TOOL_ID || run.tool_id == FILL_TOOL_ID) && run.state != ToolRunState::Finalized && run.payload.is_some())?;
    run.progress.counters.iter().find(|counter| counter.counter == 0).map(|counter| counter.value).filter(|count| *count > 0)
}

/// 🏃️ The resident run job; the framework retargets it on edits instead of restarting it.
pub fn build_retargetable_tool_run_job<A>(request: ToolRunJobRequest<'_, A>) -> Result<Option<Box<dyn ToolRunRetargetableJob<A::Config, Nest3dSnapshot, Nest3dMutation>>>, Fault>
where
    A: ArtifactApp<Snapshot = Nest3dSnapshot, Mutation = Nest3dMutation>,
    A::Config: Send + Sync + 'static,
{
    if request.purpose != ToolRunJobPurpose::Run { return Ok(None); }
    if request.tool_id == FILL_TOOL_ID {
        return Ok(Some(Box::new(job::SpatialFillRunJob::new(request.identity, request.snapshot, request.port, request.provisional, Some(&request.children)))));
    }
    if request.tool_id != TOOL_ID { return Ok(None); }
    Ok(Some(Box::new(job::Nest3dNestRunJob::with_children(request.identity, request.snapshot, request.port, request.provisional, Some(&request.children)))))
}

/// 🔍️ The job that checks the published layout against the committed head before it is accepted.
pub fn build_tool_run_job<A>(request: ToolRunJobRequest<'_, A>) -> Result<Option<ToolRunJob>, Fault>
where
    A: ArtifactApp<Snapshot = Nest3dSnapshot, Mutation = Nest3dMutation>,
{
    if request.purpose != ToolRunJobPurpose::Revalidate { return Ok(None); }
    if request.tool_id == FILL_TOOL_ID {
        return Ok(Some(Box::new(job::SpatialFillRevalidateJob::new(request.identity, request.snapshot, request.provisional, Some(&request.children)))));
    }
    if request.tool_id != TOOL_ID { return Ok(None); }
    Ok(Some(Box::new(job::Nest3dNestRevalidateJob::with_children(request.identity, request.snapshot, request.provisional, Some(&request.children)))))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
