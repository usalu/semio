//! 🧵️ Retained read-only window navigation jobs.

use crate::{RasterViewer, RasterViewCommand};
use crate::navigation::{self, RasterCompositeWindowConfigSet};
use crate::modes::view::windows::composite;
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane, Fault, ViewerApp};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

pub const IDS: &[&str] = &["setCamera", "setCameraZoom", "setCompositeViewport", "recenterComposite"];
const CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCameraZoom", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCompositeViewport", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "recenterComposite", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
];
pub const RAW_BYTES: usize = 65_536;
pub const WORK_ITEMS: usize = 4_096;
pub fn contract() -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(RAW_BYTES, WORK_ITEMS, 1, 262_144, 7_500) }

pub struct Factory { keys: Vec<ToolFactoryKey> }
impl Factory { pub fn new(controller: &str) -> Self { Self { keys: IDS.iter().map(|id| ToolFactoryKey::new(controller, *id)).collect() } } }
impl semio_framework::ToolJobFactory for Factory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<RasterViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<RasterViewer>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "raster.viewer-navigation.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for Factory {
    type Owner = ViewerApp<RasterViewer>;
    const TOOL_IDS: &'static [&'static str] = IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = CONTRACTS;
}

pub struct Proofs;
impl Proofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<RasterViewer>,
        owner_file: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.raster.raster@1/*#viewer",
        artifact_schema: "raster.document",
        factory: "Factory",
        factory_type: Factory,
        contract: ToolExecutionContract::bounded_first_step(65_536, 4_096, 1, 262_144, 7_500),
        tools: ["setCamera", "setCameraZoom", "setCompositeViewport", "recenterComposite"]
    }
}

/// 🧾️ Exposes the navigation tool proofs to the Viewer owner.
pub fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { Proofs::bounded_first_step_tool_proofs() }

pub fn extent(command: &RasterViewCommand, _: &RasterSnapshot, _: &protocol::InteractionState) -> Option<usize> {
    IDS.contains(&command.command_id()).then_some(1)
}

pub fn reduce(command: &RasterViewCommand, _: &RasterSnapshot, _: &semio_plugin::NoConfig, _: &semio_plugin::HistoryView, _: &protocol::InteractionState, _: &semio_plugin::app::InteractionHoverState, context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<RasterViewer>>>, _: &semio_plugin::AppOperationContext) -> Result<semio_plugin::Emit<semio_s_artifact_raster_raster_mutations::RasterMutation, semio_plugin::NoConfigMutation, semio_plugin::NoDraftMutation>, Fault> {
    use semio_plugin::WindowConfigApplyMutation;
    let context = context.ok_or_else(|| Fault::from("raster-view-window-required"))?;
    let view = context.view_state.as_deref().ok_or_else(|| Fault::from("raster-view-window-required"))?;
    let (target, patch) = match command {
        RasterViewCommand::Camera(value) => (None, RasterCompositeWindowConfigSet { x: Some(value.camera.x), y: Some(value.camera.y), zoom: Some(value.camera.zoom), camera_initialized: Some(true), ..Default::default() }),
        RasterViewCommand::Zoom(value) => (None, RasterCompositeWindowConfigSet { zoom: Some(value.zoom), camera_initialized: Some(true), ..Default::default() }),
        RasterViewCommand::Viewport(value) => (None, RasterCompositeWindowConfigSet { viewport_width: Some(value.width), viewport_height: Some(value.height), ..Default::default() }),
        RasterViewCommand::Recenter(value) => {
            context.window_config.as_ref().filter(|window| window.window_id() == value.target_window_id.as_str() && window.window_kind_id() == composite::RASTER_VIEW_WINDOW_COMPOSITE).ok_or_else(|| Fault::from("raster-view-window-stale"))?;
            (Some(value.target_window_id.as_str()), RasterCompositeWindowConfigSet { x: Some(value.x), y: Some(value.y), camera_initialized: Some(true), ..Default::default() })
        }
        RasterViewCommand::Noop => return Err(Fault::from("raster-view-command-invalid")),
    };
    let mutation = semio_s_artifact_raster_raster_host_navigation::RasterCompositeWindowConfigMutation::Set(patch.clone());
    if !mutation.admissible() { return Err(Fault::from("raster-view-camera-invalid")); }
    let target_view = target.map(|id| view.scope_window_instance(id).ok_or_else(|| Fault::from("raster-view-window-stale"))).transpose()?;
    let mut emit = semio_plugin::Emit::default();
    emit.window_config_mutations.push(match &target_view { Some(scoped) => navigation::addressed(scoped, patch)?, None => navigation::addressed(view, patch)? });
    Ok(emit)
}
