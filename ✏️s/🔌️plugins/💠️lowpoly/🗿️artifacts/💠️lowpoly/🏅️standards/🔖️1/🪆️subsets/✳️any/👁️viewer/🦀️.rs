//! 👁️ Lowpoly viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `LowpolyViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<LowpolyViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling `editor` module (`policyViewerPurityBreaches`).

extern crate semio_os_kernel as protocol;

//#region 🧩️Modules
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "."]
    pub mod view {
        #[path = "🎭️modes/👁️view/🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod windows {
            #[path = "🎭️modes/👁️view/🪟️windows/🌐️model/🦀️.rs"]
            pub mod model;
            #[path = "🎭️modes/👁️view/🪟️windows/📋️objects/🦀️.rs"]
            pub mod objects;
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot;
use crate::modes::view;
use crate::modes::view::windows::{model, objects};
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolySnapshot, snapshot::LOWPOLY_DIALECT, snapshot::LOWPOLY_DOCUMENT_SCHEMA};
use semio_plugin::app::{ArtifactViewer, Dialect, ViewEmit, Viewer};
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum LowpolyViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for LowpolyViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(LowpolyViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct LowpolyViewer;

impl ArtifactViewer for LowpolyViewer {
    type Snapshot = LowpolySnapshot;
    type Mutation = semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = LowpolyViewCommand;

    const DIALECT: Dialect = LOWPOLY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = LOWPOLY_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<LowpolySnapshot,semio_plugin::Fault>>{Some(||{
        Ok(default_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `LowpolyViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (camera
    /// orbit, "jump to object") is a pure addition here, never a signature change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        if let Some(mode) = model::DisplayMode::of_body_key(body_key) {
            return model::render(doc.snapshot, mode, view_state.locale).map(semio_plugin::built_to_component_tree);
        }
        match body_key {
            objects::BODY_KEY => objects::render(doc.snapshot, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, objects::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_lowpoly_viewer() -> semio_plugin::AppDefinition {
    let builder = Viewer::builder(LOWPOLY_DIALECT).document(["semio", "lowpoly"]).icon_id("shapes").mode_def(view::definition()).default_mode_id(view::LOWPOLY_VIEW_MODE_VIEW);
    let builder = model::DisplayMode::ALL.into_iter().fold(builder, |builder, mode| builder.window_kind_def(model::definition(mode)));
    builder.window_kind_def(objects::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
