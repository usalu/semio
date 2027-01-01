//! 👁️ `wav` viewer (any) — the read-only counterpart of `✏️editor` for this
//! subset (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `WavViewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<WavViewer>` is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling `editor` module (`policyViewerPurityBreaches`).

use crate::standards::riff_pcm::subsets::any::schema::mutations::WavMutation;
use crate::standards::riff_pcm::subsets::any::schema::snapshot::WavSnapshot;
use crate::viewer::wav::modes::view;
use crate::viewer::wav::modes::view::windows::main;
use crate::{STDIO_WAV_DOCUMENT_SCHEMA, WAV_DIALECT};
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
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum WavViewCommand {
    Noop,
}

impl protocol::OpBinary for WavViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(WavViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct WavViewer;

impl ArtifactViewer for WavViewer {
    type Snapshot = WavSnapshot;
    type Mutation = WavMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = WavViewCommand;

    const DIALECT: Dialect = WAV_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_WAV_DOCUMENT_SCHEMA;

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(semio_plugin::native_snapshot_export::NativeSnapshotPackExportFactory::<semio_plugin::ViewerApp<Self>>::new(&controller))
    }
    fn io() -> Option<semio_plugin::AppIo> { Some(snapshot_io()) }
    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::ViewerApp<Self>>>, output: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if request.as_ref().is_some_and(|request| request.port != semio_plugin::native_snapshot_export::SNAPSHOT_PACK_PORT) {
            return Err(semio_framework_value::ValueError::invariant("WAV media port has no producer").into());
        }
        semio_plugin::native_snapshot_export::NativeSnapshotPackExportJob::<semio_plugin::ViewerApp<Self>>::admit_original(request, output, construction, cx)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(WavSnapshot::default())
    })}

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
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale, semio_s_artifact_stdio_contract::media_transport_resource(doc, "s.stdio.wav@riff-pcm/*#viewer")).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

fn snapshot_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: STDIO_WAV_DOCUMENT_SCHEMA.into(),
        artifact_media_type: semio_framework::MediaType { class: semio_framework::MediaClass::Data, form: semio_framework::MediaForm::Value },
        ports: vec![semio_plugin::native_snapshot_export::snapshot_pack_output_port()],
        export_formats: Vec::new(), import_formats: Vec::new(),
        artifact: semio_plugin::ArtifactPresentation { id: "data.audio".into(), name: "WAV".into(), dimension: "data".into(), component_kind: "audio".into() },
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_wav_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(WAV_DIALECT).document(["semio", "wav"]).icon_id("play").mode_def(view::definition()).default_mode_id(view::MODE_ID).window_kind_def(main::definition()).default_layout(view::layout()).io(snapshot_io()).media_output(semio_plugin::native_snapshot_export::snapshot_pack_output_port()).command(semio_plugin::native_snapshot_export::snapshot_pack_export_command("wav-snapshot.pack")).build_definition()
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
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::WavViewer>>(super::create_wav_viewer).await;
    }
}
