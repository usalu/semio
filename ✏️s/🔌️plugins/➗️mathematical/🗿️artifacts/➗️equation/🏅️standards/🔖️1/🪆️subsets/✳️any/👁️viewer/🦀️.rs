//! 👁️ Equation viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `EquationViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<EquationViewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an
//! artifact or draft mutation. MUST NOT import anything from the sibling editor module (the purity
//! check forbids it outright).
//!
//! `Config`/`Presence`/`Transient` are the framework's `NoConfig`/`NoPresence`/`NoTransient` — this
//! viewer needs no persisted per-session state to render (no camera, no locale): the Geometry
//! window's table has nothing view-dependent to remember between renders.

use crate::viewer::equation::modes::view;
use crate::viewer::equation::modes::view::windows::geometry;
use crate::{EquationSnapshot, EQUATION_DIALECT, MATH_DOCUMENT_SCHEMA};
use semio_plugin::app::InteractionView;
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
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant — real per-command payload modules the way `✏️editor/🎮️commands/*`
/// carries them would be pure ceremony for a surface that never dispatches anything through `handle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, semio_framework_value::RetireOwned)]
pub enum EquationViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for EquationViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(EquationViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct EquationViewer;

impl ArtifactViewer for EquationViewer {
    /// 🧩️ Same composed-child roster as the editor — the contract is declared on BOTH surfaces.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = EquationSnapshot;
    type Mutation = crate::op::EquationMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = EquationViewCommand;

    const DIALECT: Dialect = EQUATION_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::equation_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::equation_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = MATH_DOCUMENT_SCHEMA;

    /// 🧹️ The bounded disposer `VcsArtifactApp`'s close ladder drives for the `document-store` lane.
    ///
    /// 🐛️ Left at the trait default (`None`) this surface can NEVER close: every close of a
    /// `ViewerApp<EquationViewer>` faults `interactive-job.close-owned-disposer-missing` ("app owner
    /// did not provide the required bounded disposer for document-store") and the store then reaches
    /// `Drop` without its terminal-empty witness — which on a `panic = "abort"` wasm32 guest is an
    /// `unreachable` that kills the whole instance. The codec resolver constructs every app of the
    /// bundle to read its schema and closes the ones it does not return, so a viewer missing this
    /// disposer faults `codec.*` calls that never touch the viewer at all (the exact defect
    /// `🗒️note`'s viewer documents for itself, ticket 26/09/18 slices TC3c §5f / TC3d §1 / TC3e).
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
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

    /// 🌱️ The derivable `notation`/`results`/`computed` members — see
    /// `crate::genesis_equation_child_pack`.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_equation_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<EquationSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(EquationSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `EquationViewCommand::Noop` variant never carries a
    /// config change, so this always returns the empty `ViewEmit` — no config mutation, no effect,
    /// no dirty scope. Kept as a real dispatch (not `unreachable!()`) so a future view-only action
    /// is a pure addition here, never a signature change.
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

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            geometry::BODY_KEY => geometry::render(doc.snapshot, view_state.locale),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_equation_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(EQUATION_DIALECT)
        .document(["semio", "equation"])
        .icon_id("math-app")
        .mode_def(view::definition())
        .default_mode_id(view::MATH_VIEW_MODE_VIEW)
        .window_kind_def(geometry::definition())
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
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Constants
/// 🗂️ The store envelope schema AND the plugin's registered document codec key — see
/// `crate::artifact`/`🚪️io/🦀️.rs::io`.
pub const MATH_DOCUMENT_SCHEMA: &str = "semio.equation/v1";

/// 🎯️ This artifact's dialect coordinate (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET
/// contract §1) — lives at the ARTIFACT level (not under `editor`/`viewer`) specifically so a viewer
/// file can read it without ever importing through the sibling `editor` module.
/// `artifact_kind = "s.mathematical.equation"` matches this file's own `definition()`'s
/// `"s.mathematical.schema.artifact"` capability row descriptor AND the subset schema's own
/// `#[artifact_schema(id = "s.mathematical.equation")]`
/// (`🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️component.rs`) — never guessed. `standard`/`subset`
/// match this file's own `🏅️standards/🔖️1/🪆️subsets/✳️any` location, i.e. the canonical surface id is
/// `s.mathematical.equation@1/*#editor` / `s.mathematical.equation@1/*#viewer`.
pub const EQUATION_DIALECT: Dialect = Dialect { artifact_kind: "s.mathematical.equation", standard: StandardId("1"), subset: SubsetId::ANY };
//#endregion 🔖️Constants
}
//#endregion 🧩️ArtifactItems

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
pub use crate::standards::v1::subsets::any::schema::snapshot::EquationSnapshot;

//#region 🧬️ChildRestoreProjection
/// 🧬️ The loaded-parent child projection, read off the snapshot's own derived composition fields — the ONE
/// definition the editor and the viewer both declare. The `ArtifactEditor`/`ArtifactViewer` trait default
/// refuses it (`… did not declare a loaded-parent child projection`), and since PX1 the live envelope load
/// asks for it before the decoded document may replace the store, so an undeclared app fails every live load.
pub fn equation_child_restore_projection(snapshot: &EquationSnapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, semio_plugin::Fault> {
    semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("equation.child-projection"), error.to_string()))
}
//#endregion 🧬️ChildRestoreProjection
}
//#endregion 🧩️ArtifactItems7

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::EquationViewer>>(super::create_equation_viewer).await;
    }
}
