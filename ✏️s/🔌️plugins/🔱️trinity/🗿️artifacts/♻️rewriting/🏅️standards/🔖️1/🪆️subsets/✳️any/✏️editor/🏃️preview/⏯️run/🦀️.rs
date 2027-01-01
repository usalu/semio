//! ⏯️ The read-only `rewritePreview` tool run: its declaration and the poll that keeps it in step with the rule, the bindings,
//! the selected match and the working graph.

use std::borrow::Cow;

use super::owner::{PendingRun, RewritingInstanceOwner, RunRequest};
use super::{layout_digest, request_digest, PreviewRequest};
use crate::editor::rewriting::ids::{TRINITY_REWRITING_PLAY_WINDOW_AFTER, TRINITY_REWRITING_PLAY_WINDOW_BEFORE, TRINITY_REWRITING_PLAY_WINDOW_LHS, TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS, TRINITY_REWRITING_PLAY_WINDOW_RHS};
use crate::editor::rewriting::messages::Message;
use crate::standards::v1::subsets::any::content::read;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunReasonDefinition, ToolRunReceivingLimits, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunState, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_GENERATION, TOOL_RUN_ARG_RUN_ID, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_FINALIZE_ACTION_ID, TOOL_RUN_START_ACTION_ID};
use semio_plugin::{ArtifactPendingView, DslValue, Effect, ToolDefinition};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;

pub use crate::editor::rewriting::ids::TRINITY_REWRITING_PREVIEW_TOOL as PREVIEW_TOOL_ID;
pub const PREVIEW_RUN_JOB: &str = "trinity.rewriting.previewRun";
const PREVIEW_REQUEST: u64 = 201;
/// ⏳️ After this many polls without an answer the host has dropped the request, as it does when the document is replaced under it.
const LOST_AFTER_POLLS: u8 = 3;

fn label(en: &str, de: &str) -> LocalizedLabel {
    LocalizedLabel::native(en, de)
}

/// 🛠️ The tool the app declares for the preview run.
pub fn tool_definition() -> ToolDefinition {
    let run = ToolRunDefinition {
        receiving: ToolRunReceivingLimits::REPORTS,
        mutating: false,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: label("steps", "Schritte"),
        stages: vec![ToolRunStageDefinition { id: "rewrite".into(), label: Message::Strategy.label() }],
        counters: vec![ToolRunCounterDefinition { id: "matches".into(), label: Message::Match.label() }, ToolRunCounterDefinition { id: "steps".into(), label: label("Steps", "Schritte") }],
        reasons: vec![ToolRunReasonDefinition { code: 0, id: "settled".into(), verdict: ToolRunVerdict::Success, template: label("Preview finished", "Vorschau fertig") }],
        trace: ToolRunTraceKind::Entity,
        run_job: JobKindId::new(PREVIEW_RUN_JOB),
        revalidate_job: None,
        settings: ToolRunSettingsReads::default(),
        windows: vec![TRINITY_REWRITING_PLAY_WINDOW_BEFORE.into(), TRINITY_REWRITING_PLAY_WINDOW_AFTER.into(), TRINITY_REWRITING_PLAY_WINDOW_PARAMETERS.into(), TRINITY_REWRITING_PLAY_WINDOW_LHS.into(), TRINITY_REWRITING_PLAY_WINDOW_RHS.into()],
        member: None,
    };
    ToolDefinition { run: Some(run), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(PREVIEW_TOOL_ID, label("Rewrite preview", "Umschreibvorschau"), "eye")) }
}

fn action(action: &str, args: Vec<(String, DslValue)>) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_REQUEST), action: action.into(), args: Some(DslValue::object(args)), delay_ms: 0 }
}

/// 📮️ Records the wanted request from the document in front of the user. Returns whether it changed.
pub fn refresh_request(owner: &mut RewritingInstanceOwner, state: &RewritingSnapshot, graph: &SemioGraphSnapshot) -> bool {
    let (identity, held) = owner.hold_graph(graph);
    let preview = &mut owner.preview;
    let committed = request_digest(&state.rule, &state.parameter_bindings, None, identity, 0);
    preview.observe_inputs(committed, &state.rule);
    let selected = preview.selected_match();
    let rule = preview.draft.preview_rule(&state.rule);
    let bindings = preview.effective_bindings(&state.parameter_bindings);
    let effective = if selected.is_none() && preview.epoch == 0 && matches!((&rule, &bindings), (Cow::Borrowed(_), Cow::Borrowed(_))) {
        committed
    } else {
        request_digest(&rule, &bindings, selected, identity, preview.epoch)
    };
    let digest = effective.rotate_left(1) ^ layout_digest(&state.rule_layout);
    if preview.wanted_digest() == Some(digest) {
        return false;
    }
    let request = PreviewRequest { rule: rule.into_owned(), layout: state.rule_layout.clone(), bindings: bindings.into_owned(), selected: selected.cloned(), graph: held, digest };
    preview.request(request)
}

/// 🚦️ What the poll owes the host: start a run while work is owed, finalize a complete one, wake a live one. A request
/// the host lost, or that a newer wanted result overtook, is made again.
pub fn run_effects(owner: &mut RewritingInstanceOwner, state: Option<ToolRunState>, identity: Option<(u64, u32)>) -> Vec<Effect> {
    let wanted = owner.preview.wanted_digest();
    if let Some(pending) = owner.link.requested.as_mut() {
        pending.polls = pending.polls.saturating_add(1);
        let answered = pending.run.is_some_and(|run| Some(run) != identity)
            || match pending.request {
                RunRequest::Start => !matches!(state, None | Some(ToolRunState::Finalized | ToolRunState::Aborted | ToolRunState::Faulted)),
                RunRequest::Finalize => state != Some(ToolRunState::Complete),
            };
        let patience = if pending.wanted == wanted { LOST_AFTER_POLLS } else { LOST_AFTER_POLLS - 1 };
        if !answered && pending.polls < patience {
            return Vec::new();
        }
        owner.link.requested = None;
    }
    let owes = owner.preview.owes_work();
    let ask = |request| Some(PendingRun { request, run: identity, wanted, polls: 0 });
    match (state, identity) {
        (Some(ToolRunState::Complete), Some((run, generation))) => {
            owner.link.requested = ask(RunRequest::Finalize);
            vec![action(TOOL_RUN_FINALIZE_ACTION_ID, vec![(TOOL_RUN_ARG_RUN_ID.into(), DslValue::String(run.to_string())), (TOOL_RUN_ARG_GENERATION.into(), DslValue::uint(u64::from(generation)))])]
        }
        (None | Some(ToolRunState::Finalized | ToolRunState::Aborted | ToolRunState::Faulted), _) if owes && (state != Some(ToolRunState::Faulted) || owner.link.started != wanted) => {
            owner.link.requested = ask(RunRequest::Start);
            owner.link.started = wanted;
            vec![action(TOOL_RUN_START_ACTION_ID, vec![(TOOL_RUN_ARG_TOOL_ID.into(), DslValue::String(PREVIEW_TOOL_ID.into()))])]
        }
        _ => {
            owner.wake();
            Vec::new()
        }
    }
}

/// 🔄️ One poll of the editor.
pub fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &ArtifactPendingView<'_, RewritingSnapshot>) -> Vec<Effect> {
    let run = doc.tool_run().filter(|run| run.tool_id == PREVIEW_TOOL_ID);
    owner
        .with_mut::<RewritingInstanceOwner, _>(|owner| {
            match read(doc.snapshot, doc.children) {
                Ok(graph) => { refresh_request(owner, doc.snapshot, &graph); }
                Err(_) => {
                    owner.preview.fail_read();
                    owner.link.started = None;
                    owner.link.requested = None;
                }
            }
            Ok(run_effects(owner, run.map(|run| run.state), run.map(|run| (run.identity.id.run, run.identity.generation))))
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
