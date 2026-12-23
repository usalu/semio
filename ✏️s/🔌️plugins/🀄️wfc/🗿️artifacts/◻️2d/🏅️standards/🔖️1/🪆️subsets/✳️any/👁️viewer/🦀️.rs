//! 👁️ WFC 2D viewer — the read-only counterpart of `✏️editor` for this subset. `Wfc2dViewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`, so this surface can never structurally emit
//! an artifact mutation. It must not import anything from the sibling mutation-capable surface
//! (`policyViewerPurityBreaches`), which is why it renders through its OWN preview window module
//! rather than reusing the editor's.

use crate::viewer::wfc2d::modes::view;
use crate::viewer::wfc2d::modes::view::windows::preview;
use crate::{Wfc2dMutation, Wfc2dSnapshot, WFC_2D_DIALECT, WFC_2D_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Wfc2dViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for Wfc2dViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(Wfc2dViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Wfc2dViewer;

impl ArtifactViewer for Wfc2dViewer {
    type Snapshot = Wfc2dSnapshot;
    type Mutation = Wfc2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Wfc2dViewCommand;

    const DIALECT: Dialect = WFC_2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_2D_DOCUMENT_SCHEMA;

    /// 🗃️♻️ The same owned-store declaration the editor carries: the instance close ladder walks one
    /// store lane per stage and faults the whole close with `interactive-job.close-owned-disposer-missing`
    /// (or, one layer down, `artifact store has no owner-supplied bounded disposer`) the moment a lane
    /// answers `None`. A viewer never edits these stores, but it still owns and must release them.


    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 👁️ The viewer boots the SAME committed example the editor does, so opening one board in both
    /// roles shows one scene (`📓️explore-build-verify-playground-pipeline.md` pitfall 5).
    fn reference_birth()->Option<fn()->Result<Wfc2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::two_room_corridor::document())
    })}

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            preview::WFC_2D_VIEW_BODY => preview::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key} / Unbekannter Inhalt: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_wfc2d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(WFC_2D_DIALECT)
        .document(["semio", "wfc", "2d"])
        .icon_id("network")
        .mode_def(view::definition())
        .default_mode_id(view::WFC_2D_VIEW_MODE_ID)
        .window_kind_def(preview::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems
pub mod artifact_items {
pub use crate::schema::snapshot::WFC_2D_DOCUMENT_SCHEMA;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Dialect
/// 🪪️ The one `Dialect` coordinate every surface of the `✳️any` subset binds — `s.wfc.wfc2d@1/*`.
/// It lives at the ARTIFACT level (not under `editor`/`viewer`) so a viewer file can read it without
/// importing through the sibling editor module, which `policyViewerPurityBreaches` refuses.
pub const WFC_2D_DIALECT: Dialect = Dialect { artifact_kind: WFC_2D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::Wfc2dViewer>>(super::create_wfc2d_viewer).await;
    }
}
