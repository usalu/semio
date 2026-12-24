//! 🎚️ Persisted local state for one exact BIM plan window: which plan view it shows and its navigation. The storey and the cut height are authored in the view.

use crate::editor::bim::kit::path;
use crate::editor::bim::kit::window_config;

use crate::editor::bim::kit::{recalled_pose, remember_pose, OptionSelection, ViewPose, WorksetVisibility};

window_config! {
    window: crate::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID,
    schema: "bim.plan-window.config",
    envelope: "s.bim.model.plan-window.config",
    extension: "bimplanwindowcfg",
    owner_path: "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🎚️config",
    display: "Set BIM Plan Window Configuration",
    type BimPlanWindowConfig, BimPlanWindowConfigDiff, BimPlanWindowConfigMutation, BimPlanWindowConfigOwner;
    view: String = String::new();
    framed: bool = false;
    isolated_elements: Vec<String> = Vec::new();
    hidden_elements: Vec<String> = Vec::new();
    selected_options: Vec<OptionSelection> = Vec::new();
    workset_visibility: Vec<WorksetVisibility> = Vec::new();
    cameras: Vec<ViewPose> = Vec::new();
    #[dsl(block)]
    viewport: store::Viewport2d = store::Viewport2d { x: 0.0, y: 0.0, zoom: 40.0 };
}

impl BimPlanWindowConfig {
    /// 🎥️ The configuration that shows `view` after `shown`: the camera on `shown` is remembered and the one `view` was left with comes back. All plan views share one plane, so a view this window never left keeps the current scale and place.
    pub fn showing(&self, shown: Option<&str>, view: &str) -> Self {
        let mut next = self.clone();
        if shown == Some(view) {
            next.view = view.to_owned();
            return next;
        }
        if let Some(shown) = shown.filter(|_| self.framed) {
            remember_pose(&mut next.cameras, shown, &self.viewport);
        }
        if let Some(viewport) = recalled_pose(&next.cameras, view) {
            (next.viewport, next.framed) = (viewport, true);
        }
        next.view = view.to_owned();
        next
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
