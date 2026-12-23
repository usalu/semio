//! 🎚️ Persisted local configuration for one exact Layout Preview window: its active page and its camera, and no authoring chrome.

use crate::canvas::CanvasWindow;
use crate::modes::edit::windows::config_record::{layout_window_config, LayoutFraming, DEFAULT_PAGE_ID};
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::CanvasChrome;
use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_s_artifact_layout_layout_model::LayoutCamera;
use semio_framework_value_derive::{FromValue, ToValue};

layout_window_config! {
    state: LayoutPreviewWindowConfig, patch: LayoutPreviewWindowConfigPatch, mutation: LayoutPreviewWindowConfigMutation, owner: LayoutPreviewWindowConfigOwner, kind: super::LAYOUT_PLAY_WINDOW_PREVIEW,
    artifact_id: "s.layout.layout.previewwindowconfig", extension: "layoutpreviewwindowcfg", schema: "layout.preview-windowconfig",
    descriptor_owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🎚️config", display_name: "Set Layout Preview Window Configuration",
    fields: {
        active_page_id: String = DEFAULT_PAGE_ID.into(),
        #[dsl(block)]
        camera: LayoutCamera = LayoutCamera::default(),
        #[dsl(block)]
        framing: LayoutFraming = LayoutFraming::default(),
    }
}

impl LayoutPreviewWindowConfig {
    /// 🪟️ The minimal inputs the shared canvas helpers read from this window; a read-only canvas switches no authoring chrome on.
    pub fn canvas(&self) -> CanvasWindow<'_> {
        CanvasWindow { page_id: &self.active_page_id, camera: &self.camera, chrome: CanvasChrome::default(), rulers: false, framing: &self.framing, notice: &[] }
    }
}

/// 🎚️ The retained configuration of an exact Preview window; a window that was never written, or of another kind, reads the defaults.
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> LayoutPreviewWindowConfig {
    snapshot.filter(|snapshot| snapshot.window_kind_id() == super::LAYOUT_PLAY_WINDOW_PREVIEW).and_then(|snapshot| snapshot.get::<LayoutPreviewWindowConfigOwner>().cloned()).unwrap_or_default()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> LayoutPreviewWindowConfig {
    from_snapshot(view.window)
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<LayoutPreviewWindowConfigOwner>()
}
