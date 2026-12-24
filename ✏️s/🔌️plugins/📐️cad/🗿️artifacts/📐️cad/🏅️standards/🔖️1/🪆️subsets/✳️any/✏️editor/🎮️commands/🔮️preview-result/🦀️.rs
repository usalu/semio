//! 🔮️ CAD play app command: one hop of the live result of a running tool. It advances the edit its window wants by one short
//! slice and sends the next hop while work remains, so pointer moves are served between two slices. It edits nothing: the
//! result waits in the window's slot, where the view reads it and the commit takes it.

use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_interaction::result::{forget, landed, progressed, run_slice, take_hop, want, Slice};
use semio_s_artifact_cad_cad_interaction::CadEngagementScratch;
use semio_s_artifact_cad_cad_interaction::work_plane::WorkPlane;
use semio_s_artifact_cad_cad_inferences::next_cad_id;
use semio_s_artifact_cad_cad_kit::{cad_active_plane, cad_attach_scene_on, cad_commit_scene_on, cad_pane_suffix, result_slot, CadDispatchCtx};
use semio_s_artifact_cad_cad_model::snapshot::{CadPaneId, CadSnapshot};
use semio_s_artifact_cad_cad_modes::windows::{self, config::{cad_pane_of_window, runtime_of}};
use semio_s_artifact_cad_cad_mutations::CadMutation;

/// 🐇️ The action a hop dispatches.
pub const PREVIEW_RESULT_ACTION: &str = "previewResult";
/// 🪪️ The request id every hop carries; its window rides on the arguments.
const PREVIEW_RESULT_REQUEST: u64 = 211;

/// 🐇️ The effect that sends the next hop for `window`, unless one is on its way or nothing is left to compute in `slot`.
pub fn hop(slot: &str, window: &str) -> Option<Effect> {
    take_hop(slot).then(|| dispatch(PREVIEW_RESULT_ACTION, &[("windowId", window)]))
}

/// 🙋️ Tells `slot` what the tool of its window wants to see of the document as it is now.
pub fn want_result(slot: &str, doc: &ArtifactView<'_, CadSnapshot>, mut session: Option<CadEngagementScratch>, plane: WorkPlane) {
    if let Some(session) = session.as_mut() {
        cad_attach_scene_on(session, doc.snapshot, &doc.children, plane);
    }
    want(slot, session.as_ref());
}

fn dispatch(action: &str, args: &[(&str, &str)]) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_RESULT_REQUEST), action: action.into(), args: Some(DslValue::object(args.iter().map(|(name, value)| (name.to_string(), DslValue::String(value.to_string()))))), delay_ms: 0 }
}

/// 🖼️ The window body that draws `pane`.
fn body_key(pane: CadPaneId) -> &'static str {
    match pane {
        CadPaneId::Shape => windows::shape::BODY_KEY,
        CadPaneId::Building => windows::building::BODY_KEY,
        CadPaneId::Energy => windows::energy::BODY_KEY,
        CadPaneId::StructureClassic => windows::structure_classic::BODY_KEY,
    }
}

/// 🖌️ What the host draws again: the tool's own rows and `window_bodies`.
fn shown(window_bodies: Vec<String>) -> semio_framework::kernel::UiDirtyScope {
    semio_framework::kernel::UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "preview-result")]
pub struct PreviewResult {
    pub window_id: String,
}

pub fn handle(payload: &PreviewResult, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let window = payload.window_id.as_str();
    let slot = result_slot(doc.snapshot, window);
    landed(&slot);
    let Some(view) = ctx.view_state.as_ref() else { return Ok(Emit::default()) };
    let Ok(pane) = cad_pane_of_window(view, window) else {
        forget(&slot);
        return Ok(Emit::default());
    };
    let runtime = runtime_of(cfg, &ctx.window_transient);
    let plane = cad_active_plane(&runtime, doc.snapshot);
    if view.window_id.as_deref() == Some(window) {
        want_result(&slot, doc, runtime.engagement_session, plane);
    }
    let slice = run_slice(&slot, &|| cad_commit_scene_on(doc.snapshot, &doc.children, pane, plane), &next_cad_id);
    let commit = (slice == Slice::Settled { armed: true }).then(|| dispatch("engagementSubmit", &[("windowId", window), ("pane", cad_pane_suffix(pane))]));
    let ui_scope = match slice {
        Slice::Settled { .. } => shown(vec![body_key(pane).to_string()]),
        Slice::Working if progressed(&slot) => shown(Vec::new()),
        Slice::Working | Slice::Idle => semio_framework::kernel::UiDirtyScope::None,
    };
    Ok(Emit { effects: hop(&slot, window).into_iter().chain(commit).collect(), ui_scope, ..Emit::default() })
}
