//! 👁️ Trinity Jack viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `TrinityJackViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<TrinityJackViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::standards::v1::subsets::any::schema::mutations::TrinityGraphMutation;
use crate::viewer::jack::modes::view;
use crate::viewer::jack::modes::view::windows::graph;
use crate::standards::v1::subsets::any::schema::snapshot::{empty_trinity_graph_snapshot, JackSnapshot};
use crate::standards::v1::subsets::any::schema::graph::{TRINITY_GRAPH_SCHEMA, TRINITY_JACK_DIALECT};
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum TrinityJackViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for TrinityJackViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(TrinityJackViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct TrinityJackViewer<C:crate::standards::v1::subsets::any::schema::composition::JackComposition>(std::marker::PhantomData<C>);

impl<C:crate::standards::v1::subsets::any::schema::composition::JackComposition> ArtifactViewer for TrinityJackViewer<C> {
    /// 🧩️ The same member roster the editor declares — see `TrinityJackPlayApp`'s `Members`.
    type Members = C::Members;
    type Snapshot = JackSnapshot;
    type Mutation = TrinityGraphMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = TrinityJackViewCommand;

    const DIALECT: Dialect = TRINITY_JACK_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::standards::v1::subsets::any::schema::snapshot::jack_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::standards::v1::subsets::any::schema::snapshot::jack_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = TRINITY_GRAPH_SCHEMA;

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
        C::genesis_child_pack(snapshot, slot, child_id)
    }

    fn reference_birth()->Option<fn()->Result<JackSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(C::initial_viewer_snapshot())
    })}

    /// 👁️ Structurally read-only: the sole `TrinityJackViewCommand::Noop` variant never carries a
    /// config change, so this always returns the empty `ViewEmit` — no config mutation, no effect, no
    /// dirty scope. Kept as a real dispatch (not an `unreachable!()`) so a future view-only action is
    /// a pure addition here, never a signature change.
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
        match body_key {
            graph::BODY_KEY => {
                let content = C::bind(doc.snapshot, &doc.children).map_err(|fault| semio_plugin::PluginAssemblyError::new("trinity.jack.content", fault.message))?;
                graph::render(doc.snapshot, &content, view_state.locale).map(semio_plugin::built_to_component_tree)
            }
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_trinity_jack_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(TRINITY_JACK_DIALECT)
        .document(["semio", "trinity", "jack"])
        .icon_id("trinity")
        .mode_def(view::definition())
        .default_mode_id(view::TRINITY_JACK_VIEW_MODE_VIEW)
        .window_kind_def(graph::definition())
        .default_layout(view::layout())
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::TrinityJackViewer>>(super::create_trinity_jack_viewer).await;
    }
}
