//! 👁️ Wires viewer — the read-only counterpart of the sibling editor module for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `WiresViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<WiresViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the editor module (`policyViewerPurityBreaches`).

use crate::viewer::wires::modes::view;
use crate::viewer::wires::modes::view::windows::canvas;
use crate::{WiresSnapshot, MINDMAP_WIRES_SCHEMA, WIRES_DIALECT};
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ComponentTree;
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
use semio_plugin::UiAssemblyResult;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way the sibling editor module's
/// `🎮️commands/*` carries them would be pure ceremony for a surface that never dispatches anything
/// through `handle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum WiresViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for WiresViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(WiresViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct WiresViewer;

impl ArtifactViewer for WiresViewer {
    /// 🧩️ The same member roster the editor declares — see `ReasoningWiresPlayApp`'s `Members`.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = WiresSnapshot;
    type Mutation = crate::WiresMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = WiresViewCommand;

    const DIALECT: Dialect = WIRES_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::wires_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::wires_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = MINDMAP_WIRES_SCHEMA;

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_wires_child_pack(snapshot, slot, child_id)
    
})())
}

    /// 🔐️ The artifact's own document-store owner catalogue, identical to the sibling editor's: a viewer holds the same
    /// snapshot and must retire its owned values the same way, never through the framework's generic bounded owners.
    fn reference_birth()->Option<fn()->Result<WiresSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::empty_wires_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `WiresViewCommand::Noop` variant never carries a config
    /// change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no dirty
    /// scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action (pan/zoom
    /// persisted per-viewer) is a pure addition here, never a signature change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        match body_key {
            canvas::WIRES_VIEW_BODY_CANVAS => canvas::render(&crate::wires_composed_from_children(doc.snapshot, &doc.children).map_err(|fault| semio_plugin::PluginAssemblyError::new(fault.code.0, fault.message))?, view_state.locale),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "wires diagnostic admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_wires_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(WIRES_DIALECT)
        .document(["semio", "reasoning", "mindmap", "wires"])
        .icon_id("reasoning-wires")
        .mode_def(view::definition())
        .default_mode_id(view::WIRES_VIEW_MODE_VIEW)
        .window_kind_def(canvas::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
pub use crate::schema::snapshot::WiresSnapshot;

//#region 🧬️ChildRestoreProjection
/// 🧬️ The loaded-parent child projection, read off the snapshot's own derived composition fields — the ONE
/// definition the editor and the viewer both declare. The `ArtifactEditor`/`ArtifactViewer` trait default
/// refuses it (`… did not declare a loaded-parent child projection`), and since PX1 the live envelope load
/// asks for it before the decoded document may replace the store, so an undeclared app fails every live load.
pub fn wires_child_restore_projection(snapshot: &WiresSnapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, semio_plugin::Fault> {
    semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wires.child.projection"), error.to_string()))
}
//#endregion 🧬️ChildRestoreProjection
}
//#endregion 🧩️ArtifactItems6

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::WiresViewer>>(super::create_wires_viewer).await;
    }
}
