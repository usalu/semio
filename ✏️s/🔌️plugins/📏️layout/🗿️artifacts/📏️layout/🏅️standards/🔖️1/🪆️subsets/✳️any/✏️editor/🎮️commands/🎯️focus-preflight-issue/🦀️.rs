//! 🎯️ App-wide `focus-preflight-issue`: selects the offending frame and requests a framing of it in every mounted Blueprint window.

use semio_plugin::{ViewModel, WindowConfigMutation};
use semio_s_artifact_layout_layout_editor_commands::faults::ISSUE_TARGET_UNKNOWN;
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::{LayoutBlueprintWindowConfigOwner, LayoutWindowConfigMutation, LayoutWindowConfigPatch};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::config_record::LayoutFraming;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::zoom::{frame_extent, page_bounds, PADDING};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::resolve_page_where;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focus-preflight-issue")]
pub struct FocusPreflightIssue {
    pub object_id: Option<String>,
    pub page_id: Option<String>,
}

/// 🎯️ The page and the extent `[x, y, w, h]` a preflight issue names: the rotated extent of the frame, its own or inherited from the parent page, on the named page or else the first that shows it, else the whole named page; `None` when neither exists.
pub fn issue_target(doc: &LayoutSnapshot, payload: &FocusPreflightIssue) -> Option<(String, [f64; 4])> {
    let named = payload.page_id.as_deref().and_then(|id| doc.pages.iter().find(|page| page.id == id));
    let frame = payload.object_id.as_deref().and_then(|id| named.into_iter().chain(doc.pages.iter()).find_map(|page| resolve_page_where(doc, page, |frame_id, _| frame_id == id).into_iter().next().map(|entry| (page, entry.frame))));
    match (frame, named) {
        (Some((page, frame)), _) => Some((page.id.clone(), frame_extent(frame.bounds()))),
        (None, Some(page)) => Some((page.id.clone(), page_bounds(page))),
        (None, None) => None,
    }
}

/// 🪟️ One config mutation per mounted Blueprint window: its active page becomes the issue's page and it requests a framing of the issue bounds at `revision`.
pub fn frame_in_blueprint_windows(payload: &FocusPreflightIssue, doc: &LayoutSnapshot, view: &ViewModel, revision: u32) -> Vec<WindowConfigMutation> {
    let Some((page_id, bounds)) = issue_target(doc, payload) else { return Vec::new() };
    let patch = LayoutWindowConfigPatch { active_page_id: Some(page_id), framing: Some(LayoutFraming::request(bounds, PADDING, revision)), ..Default::default() };
    view.window_instances.iter().filter(|window| window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT)
        .map(|window| WindowConfigMutation::of::<LayoutBlueprintWindowConfigOwner>(&window.id, LayoutWindowConfigMutation::Update { patch: patch.clone() }))
        .collect()
}

/// 👁️ `object_id` used to write straight into `LayoutConfigMutation::SetSelection`; selection is
/// framework-owned now (domain "elements"), so a hit asks the host to redispatch `interactionSelect`
/// via an effect instead — see [`semio_s_artifact_layout_layout_editor_commands::layout_select_effect`].
pub fn handle(payload: &FocusPreflightIssue, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    issue_target(doc.snapshot, payload).ok_or_else(|| ISSUE_TARGET_UNKNOWN.fault())?;
    let mut effects = Vec::new();
    if let Some(object_id) = &payload.object_id {
        effects.push(semio_s_artifact_layout_layout_editor_commands::layout_select_effect(std::slice::from_ref(object_id), "replace"));
    }
    Ok(Emit { effects, ..Emit::default() })
}
