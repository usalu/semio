//! 🎚️ Persisted local state for one exact BIM section window: which section or elevation view it shows and its navigation. The plane and the depth are authored in the view.

use crate::editor::bim::kit::window_config;

use crate::editor::bim::kit::{recalled_pose, remember_pose, OptionSelection, ViewPose, WorksetVisibility};

window_config! {
    window: crate::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID,
    schema: "bim.section-window.config",
    envelope: "s.bim.model.section-window.config",
    extension: "bimsectionwindowcfg",
    owner_path: "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📐️section/🎚️config",
    display: "Set BIM Section Window Configuration",
    type BimSectionWindowConfig, BimSectionWindowConfigDiff, BimSectionWindowConfigMutation, BimSectionWindowConfigOwner;
    view: String = String::new();
    framed: bool = false;
    isolated_elements: Vec<String> = Vec::new();
    hidden_elements: Vec<String> = Vec::new();
    selected_options: Vec<OptionSelection> = Vec::new();
    workset_visibility: Vec<WorksetVisibility> = Vec::new();
    cameras: Vec<ViewPose> = Vec::new();
    #[dsl(block)]
    viewport: store::Viewport2d = store::Viewport2d { x: 5.0, y: -1.5, zoom: 40.0 };
}

impl BimSectionWindowConfig {
    /// 🎥️ The configuration that shows `view` after `shown`: the camera on `shown` is remembered and the one `view` was left with comes back. Every section has its own plane, so a view this window never left is framed anew.
    pub fn showing(&self, shown: Option<&str>, view: &str) -> Self {
        let mut next = self.clone();
        if shown == Some(view) {
            next.view = view.to_owned();
            return next;
        }
        if let Some(shown) = shown.filter(|_| self.framed) {
            remember_pose(&mut next.cameras, shown, &self.viewport);
        }
        match recalled_pose(&next.cameras, view) {
            Some(viewport) => (next.viewport, next.framed) = (viewport, true),
            None => next.framed = false,
        }
        next.view = view.to_owned();
        next
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
