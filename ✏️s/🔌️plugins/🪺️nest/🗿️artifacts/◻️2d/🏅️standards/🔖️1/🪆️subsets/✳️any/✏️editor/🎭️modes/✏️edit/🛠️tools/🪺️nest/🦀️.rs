//! 🪺️ The nest tool as the editor knows it: the run definition, its start effect and the preview a run publishes. The run job itself is installed behind [`build_retargetable_tool_run_job`].

pub use semio_s_artifact_nest_2d_run::nest::{active_kind, job, run_view_for_revision, session, Nest2dRunView, RunKind, CURVE_FILL_TOOL_ID, REASON_LAYOUT_TOO_LARGE, SHEET_FILL_TOOL_ID, TOOL_ID};

use crate::editor::nest2d::config::Nest2dConfig;
use crate::editor::nest2d::modes::edit::windows;
use crate::editor::nest2d::Nest2dEditor;
use crate::{Nest2dMutation, Nest2dSnapshot};
use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunTraceKind, ToolRunVerdict};
use semio_plugin::{ArtifactApp, EditorApp, Fault, ToolDefinition, ToolRunJob, ToolRunJobPurpose, ToolRunJobRequest, ToolRunRetargetableJob};
use semio_ui_locale::LocalizedLabel;

const SHEET_FILL_JOB_KIND: &str = "s.nest.nest2d.fill-sheet.run";
const SHEET_FILL_REVALIDATE_JOB_KIND: &str = "s.nest.nest2d.fill-sheet.revalidate";
const CURVE_FILL_JOB_KIND: &str = "s.nest.nest2d.fill-curve.run";
const CURVE_FILL_REVALIDATE_JOB_KIND: &str = "s.nest.nest2d.fill-curve.revalidate";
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
    let run = nest_run_definition(LocalizedLabel::native("Preparing shapes", "Formen vorbereiten"));
    ToolDefinition { run: Some(run), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Nest", "Verschachteln"), "play")) }
}

/// 📏️ Progressive curve fill using the regular layout and report surfaces.
pub fn curve_fill_definition() -> ToolDefinition {
    let run = ToolRunDefinition {
        run_job: JobKindId::new(CURVE_FILL_JOB_KIND),
        revalidate_job: Some(JobKindId::new(CURVE_FILL_REVALIDATE_JOB_KIND)),
        ..nest_run_definition(LocalizedLabel::native("Preparing curve", "Kurve vorbereiten"))
    };
    ToolDefinition { run: Some(run), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(CURVE_FILL_TOOL_ID, LocalizedLabel::native("Fill Curve", "Kurve füllen"), "play")) }
}

fn nest_run_definition(preparing: LocalizedLabel) -> ToolRunDefinition {
    let mut run = run_definition();
    run.stages.extend([
        ToolRunStageDefinition { id: "prepare".into(), label: preparing },
        ToolRunStageDefinition { id: "warm".into(), label: LocalizedLabel::native("Preparing placements", "Platzierungen vorbereiten") },
        ToolRunStageDefinition { id: "curve-ready".into(), label: LocalizedLabel::native("Curve ready", "Kurve bereit") },
    ]);
    run
}

/// 📐️ Progressive sheet fill with automatic guarded publication.
pub fn sheet_fill_definition() -> ToolDefinition {
    let mut run = ToolRunDefinition {
        run_job: JobKindId::new(SHEET_FILL_JOB_KIND),
        revalidate_job: Some(JobKindId::new(SHEET_FILL_REVALIDATE_JOB_KIND)),
        finalization: semio_framework_tool_run::ToolRunFinalization::Automatic,
        ..run_definition()
    };
    run.stages.push(ToolRunStageDefinition { id: "prepare".into(), label: LocalizedLabel::native("Preparing placements", "Platzierungen vorbereiten") });
    ToolDefinition { run: Some(run), ..semio_framework_async::poll::resolve_ready(ToolDefinition::new(SHEET_FILL_TOOL_ID, LocalizedLabel::native("Fill Sheets", "Platten füllen"), "play")) }
}

/// ⏯️ A mutating run: document edits are revalidated and changed settings resume it.
pub fn run_definition() -> ToolRunDefinition {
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
        reasons: vec![ToolRunReasonDefinition { code: REASON_LAYOUT_TOO_LARGE, id: "layout-operation-too-large".into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("A placement is too large to publish.", "Eine Platzierung ist zu groß zum Veröffentlichen.") }],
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
    start(window_id, TOOL_ID)
}

/// ▶️ Starts the curve fill run in the current window.
pub fn start_curve_fill(window_id: &str) -> semio_framework::kernel::Effect {
    start(window_id, CURVE_FILL_TOOL_ID)
}

/// ▶️ Starts the sheet fill run in the current window.
pub fn start_sheet_fill(window_id: &str) -> semio_framework::kernel::Effect {
    start(window_id, SHEET_FILL_TOOL_ID)
}

fn start(window_id: &str, tool_id: &str) -> semio_framework::kernel::Effect {
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: semio_framework_tool_run::TOOL_RUN_START_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID: tool_id, semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID: window_id})),
        delay_ms: 0,
    }
}

/// 🏃️ The resident run job of the nest tool; the framework retargets it on edits instead of restarting it.
pub fn build_retargetable_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Nest2dEditor>>) -> Result<Option<Box<dyn ToolRunRetargetableJob<<EditorApp<Nest2dEditor> as ArtifactApp>::Config, Nest2dSnapshot, Nest2dMutation>>>, Fault> {
    if request.purpose != ToolRunJobPurpose::Run { return Ok(None); }
    if request.tool_id == SHEET_FILL_TOOL_ID {
        if request.snapshot.rules.linear.is_some() {
            return Err(Fault::from("Sheet fill requires sheet nesting mode. / Das Füllen von Platten erfordert den Flächenmodus."));
        }
        return Ok(Some(Box::new(job::SheetFillRunJob::new(request.identity, request.snapshot, request.port, request.provisional))));
    }
    if request.tool_id != TOOL_ID && request.tool_id != CURVE_FILL_TOOL_ID { return Ok(None); }
    let job = if request.tool_id == CURVE_FILL_TOOL_ID {
        if request.snapshot.rules.linear.is_none() {
            return Err(Fault::from("Curve fill requires a target curve. / Zum Füllen ist eine Zielkurve erforderlich."));
        }
        job::Nest2dNestRunJob::with_fill(request.identity, request.snapshot, request.port, request.provisional)
    } else {
        job::Nest2dNestRunJob::new(request.identity, request.snapshot, request.port, request.provisional)
    };
    Ok(Some(Box::new(job)))
}

/// 🔍️ The job that checks the published layout against the committed head before it is accepted.
pub fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Nest2dEditor>>) -> Result<Option<ToolRunJob>, Fault> {
    if request.purpose != ToolRunJobPurpose::Revalidate { return Ok(None); }
    if request.tool_id == SHEET_FILL_TOOL_ID {
        return Ok(Some(Box::new(job::Nest2dNestRevalidateJob::with_sheet_fill(request.identity, request.snapshot, request.provisional))));
    }
    if request.tool_id != TOOL_ID && request.tool_id != CURVE_FILL_TOOL_ID { return Ok(None); }
    let job = if request.tool_id == CURVE_FILL_TOOL_ID {
        job::Nest2dNestRevalidateJob::with_fill(request.identity, request.snapshot, request.provisional)
    } else {
        job::Nest2dNestRevalidateJob::new(request.identity, request.snapshot, request.provisional)
    };
    Ok(Some(Box::new(job)))
}


#[cfg(test)]
mod registration_tests {
    #[test]
    fn curve_ready_has_its_own_stage_in_nest_and_fill() {
        use semio_ui_locale::{Locale, Terminology};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/curve-fill-stage.json")).unwrap();
        use semio_s_artifact_nest_2d_run::nest::LINEAR_READY_STAGE;
        let nest = super::definition().run.unwrap();
        let fill = super::curve_fill_definition().run.unwrap();
        assert_eq!(u64::from(LINEAR_READY_STAGE), fixture["curve"]["index"].as_u64().unwrap());
        for (run, key) in [(&nest, "curve"), (&fill, "curve"), (&nest, "sheet"), (&fill, "sheet")] {
            let index = fixture[key]["index"].as_u64().unwrap() as usize;
            let stage = &run.stages[index];
            assert_eq!(stage.id, fixture[key]["id"].as_str().unwrap());
            for (locale, lang) in [(Locale::En, "en"), (Locale::De, "de")] {
                assert_eq!(stage.label.resolve(Terminology::Native, locale).to_string(), fixture[key][lang].as_str().unwrap());
            }
        }
    }

    #[test]
    fn run_updates_every_editor_window() {
        use super::*;
        assert_eq!(run_definition().windows, [windows::layout::WINDOW, windows::parts::WINDOW, windows::stock::WINDOW, windows::report::WINDOW]);
        assert_eq!(run_definition().reason(REASON_LAYOUT_TOO_LARGE).unwrap().id, "layout-operation-too-large");
    }
}
