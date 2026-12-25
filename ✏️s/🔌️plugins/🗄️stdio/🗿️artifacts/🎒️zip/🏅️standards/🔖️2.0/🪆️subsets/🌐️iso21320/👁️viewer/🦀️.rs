//! 👁️ Zip viewer (2.0/🌐️iso21320) — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `ZipIso21320Viewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<ZipIso21320Viewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact mutation.
//! Must not import anything from the sibling mutation-capable surface (policy forbids the substring
//! outright, including inside comments).

use crate::viewer::zip::iso21320::modes::view;
use crate::viewer::zip::iso21320::modes::view::windows::main;
use crate::{ZipMutation, ZipSnapshot, STDIO_ZIP_DOCUMENT_SCHEMA};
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
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;

//#region 🔖️Dialect
/// 🎯️ This surface's dialect coordinate — `s.stdio.zip@2.0/iso21320`. Kept as its own independent
/// const (never imported from the sibling authoring surface) so this file can never reach the
/// mutation-capable module even transitively.
pub const ZIP_ISO21320_VIEWER_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("iso21320") };
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions (no utilities, no mutations), so its typed command channel has
/// exactly one inert variant.
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZipIso21320ViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for ZipIso21320ViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(ZipIso21320ViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct ZipIso21320Viewer;

impl ArtifactViewer for ZipIso21320Viewer {
    type Snapshot = ZipSnapshot;
    type Mutation = ZipMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = ZipIso21320ViewCommand;

    const DIALECT: Dialect = ZIP_ISO21320_VIEWER_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_ZIP_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<ZipSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(ZipSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `ZipIso21320ViewCommand::Noop` variant never carries a
    /// config change, so this always returns the empty `ViewEmit`.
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
            main::BODY_KEY => main::render(doc.snapshot, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_zip_iso21320_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(ZIP_ISO21320_VIEWER_DIALECT)
        .document(["stdio", "zip", "iso21320"])
        .icon_id("archive")
        .mode_def(view::definition())
        .default_mode_id(view::ZIP_ISO21320_VIEW_MODE_ID)
        .window_kind_def(main::definition())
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
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::ZipIso21320Viewer>>(super::create_zip_iso21320_viewer).await;
    }
}
