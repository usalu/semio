//! 🎚️ Persisted local configuration for one exact Layout Blueprint window: its active page, camera, framing request and chrome options.

use crate::canvas::CanvasWindow;
use crate::modes::edit::windows::config_record::{layout_window_config, LayoutFraming, DEFAULT_PAGE_ID};
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::CanvasChrome;
use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_s_artifact_layout_layout_model::LayoutCamera;
use semio_framework_value_derive::{FromValue, ToValue};

layout_window_config! {
    state: LayoutWindowConfig, patch: LayoutWindowConfigPatch, mutation: LayoutWindowConfigMutation, owner: LayoutBlueprintWindowConfigOwner, kind: super::LAYOUT_PLAY_WINDOW_BLUEPRINT,
    artifact_id: "s.layout.layout.windowconfig", extension: "layoutwindowcfg", schema: "layout.windowconfig",
    descriptor_owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🎚️config", display_name: "Set Layout Blueprint Window Configuration",
    fields: {
        active_page_id: String = DEFAULT_PAGE_ID.into(),
        #[dsl(block)]
        camera: LayoutCamera = LayoutCamera::default(),
        #[dsl(block)]
        framing: LayoutFraming = LayoutFraming::default(),
        show_guides: bool = true,
        show_margins: bool = true,
        show_inherited_frames: bool = true,
        show_rulers: bool = true,
        snapping: bool = true,
    }
}


/// 🪟️ The exact fields one window-config update sets. Fields a window kind does not own are refused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutWindowSet {
    pub active_page_id: Option<String>,
    pub camera: Option<LayoutCamera>,
    pub framing: Option<LayoutFraming>,
    pub show_guides: Option<bool>,
    pub show_margins: Option<bool>,
    pub show_inherited_frames: Option<bool>,
    pub show_rulers: Option<bool>,
    pub snapping: Option<bool>,
}

impl LayoutWindowSet {
    /// 🩹 The set that writes every field of `config`.
    pub fn replacing(config: &LayoutWindowConfig) -> Self {
        Self { active_page_id: Some(config.active_page_id.clone()), camera: Some(config.camera.clone()), framing: Some(config.framing.clone()), show_guides: Some(config.show_guides), show_margins: Some(config.show_margins), show_inherited_frames: Some(config.show_inherited_frames), show_rulers: Some(config.show_rulers), snapping: Some(config.snapping) }
    }

    pub fn page(page_id: impl Into<String>) -> Self {
        Self { active_page_id: Some(page_id.into()), ..Self::default() }
    }

    pub fn camera(camera: LayoutCamera) -> Self {
        Self { camera: Some(camera), ..Self::default() }
    }

    pub fn framing(framing: LayoutFraming) -> Self {
        Self { framing: Some(framing), ..Self::default() }
    }

    pub fn page_camera(page_id: impl Into<String>, camera: LayoutCamera) -> Self {
        Self { active_page_id: Some(page_id.into()), camera: Some(camera), ..Self::default() }
    }

    fn chrome(&self) -> bool {
        self.show_guides.is_some() || self.show_margins.is_some() || self.show_inherited_frames.is_some() || self.show_rulers.is_some() || self.snapping.is_some()
    }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<LayoutBlueprintWindowConfigOwner>()
}

impl LayoutWindowConfig {
    /// ☑️ The chrome layers this window's options switch on.
    pub fn chrome(&self) -> CanvasChrome {
        CanvasChrome { guides: self.show_guides, margins: self.show_margins, inherited_frames: self.show_inherited_frames }
    }

    /// 🪟️ The minimal inputs the shared canvas helpers read from this window.
    pub fn canvas(&self) -> CanvasWindow<'_> {
        CanvasWindow { page_id: &self.active_page_id, camera: &self.camera, chrome: self.chrome(), rulers: self.show_rulers, framing: &self.framing, notice: &[] }
    }
}

/// 🎚️ The retained configuration of an exact Blueprint window; a window that was never written, or of another kind, reads the defaults.
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> LayoutWindowConfig {
    snapshot.filter(|snapshot| snapshot.window_kind_id() == super::LAYOUT_PLAY_WINDOW_BLUEPRINT).and_then(|snapshot| snapshot.get::<LayoutBlueprintWindowConfigOwner>().cloned()).unwrap_or_default()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> LayoutWindowConfig {
    from_snapshot(view.window)
}

/// 🎯️ Binds `set` to the exact window instance the action came from and to the owner of that window's kind: no window, a stale window or a foreign kind is a refusal.
pub fn addressed_set(view: &semio_plugin::ViewModel, set: LayoutWindowSet) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    use crate::modes::edit::windows::preview::config::{LayoutPreviewWindowConfigMutation, LayoutPreviewWindowConfigOwner, LayoutPreviewWindowConfigPatch};
    let id = view.window_id.as_deref().ok_or_else(|| crate::faults::WINDOW_REQUIRED.fault())?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| crate::faults::WINDOW_STALE.fault())?;
    match kind {
        super::LAYOUT_PLAY_WINDOW_BLUEPRINT => {
            let patch = LayoutWindowConfigPatch { active_page_id: set.active_page_id, camera: set.camera, framing: set.framing, show_guides: set.show_guides, show_margins: set.show_margins, show_inherited_frames: set.show_inherited_frames, show_rulers: set.show_rulers, snapping: set.snapping };
            Ok(semio_plugin::WindowConfigMutation::of::<LayoutBlueprintWindowConfigOwner>(id, LayoutWindowConfigMutation::Update { patch }))
        }
        crate::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW if !set.chrome() => {
            let patch = LayoutPreviewWindowConfigPatch { active_page_id: set.active_page_id, camera: set.camera, framing: set.framing };
            Ok(semio_plugin::WindowConfigMutation::of::<LayoutPreviewWindowConfigOwner>(id, LayoutPreviewWindowConfigMutation::Update { patch }))
        }
        crate::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW => Err(crate::faults::WINDOW_OPTION_UNSUPPORTED.fault()),
        _ => Err(crate::faults::WINDOW_KIND_REQUIRED.fault()),
    }
}
