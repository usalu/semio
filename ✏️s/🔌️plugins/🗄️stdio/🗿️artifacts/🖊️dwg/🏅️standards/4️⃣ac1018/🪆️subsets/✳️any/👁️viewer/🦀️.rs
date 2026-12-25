//! 👁️ DWG AC1018 viewer — the AC1024 read-only canvas under the AC1018 dialect. MUST NOT reference the sibling editor module.

use semio_framework_2d_compute::EngineHandles;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::app::InteractionView;
use semio_plugin::{ArtifactView, ArtifactViewer, ConfigView, Fault, NoConfig, NoConfigMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, ViewEmit, Viewer};
use semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::{self as base, modes::view::windows::main};
use semio_s_artifact_stdio_dwg_model::standards::v_ac1018::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_model::standards::v_ac1018::subsets::any::schema::snapshot::DwgSnapshot;

//#region 🔖️Dialect
pub const DWG_AC1018_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018"), subset: SubsetId::ANY };
pub const DWG_AC1018_DOCUMENT_SCHEMA: &str = "stdio.dwg";
const CONTROLLER_ID: &str = "s.stdio.dwg@ac1018/*#viewer";
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum DwgAc1018ViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for DwgAc1018ViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(DwgAc1018ViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct DwgAc1018Viewer;

impl ArtifactViewer for DwgAc1018Viewer {
    type Snapshot = DwgSnapshot;
    type Mutation = DwgMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = DwgAc1018ViewCommand;

    const DIALECT: Dialect = DWG_AC1018_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = DWG_AC1018_DOCUMENT_SCHEMA;

    fn reference_birth() -> Option<fn() -> Result<DwgSnapshot, Fault>> {
        Some(|| Ok(DwgSnapshot::default()))
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(base::topology(doc.snapshot))
    }

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
    fn handle(_command: &Self::Command, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>, _view_state: Option<&semio_plugin::ViewModel>, _engines: &EngineHandles) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        base::render_body(CONTROLLER_ID, body_key, doc.snapshot, 0, &[], &[], &[], view_state)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let handles = |domain: &str| interaction.selection(domain).ids.iter().filter_map(|id| id.parse().ok()).collect::<Vec<u64>>();
        base::render_body(CONTROLLER_ID, body_key, doc.snapshot, handles(main::SPACE_DOMAIN).first().copied().unwrap_or(0), &handles(main::OBJECT_DOMAIN), &handles(main::HIDDEN_DOMAIN), &base::canvas::peer_selections(interaction, main::OBJECT_DOMAIN), view_state).map(Some).map_err(Into::into)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_dwg_ac1018_viewer() -> semio_plugin::AppDefinition {
    base::viewer_definition(Viewer::builder(DWG_AC1018_DIALECT).document(["stdio", "dwgac1018"]))
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
