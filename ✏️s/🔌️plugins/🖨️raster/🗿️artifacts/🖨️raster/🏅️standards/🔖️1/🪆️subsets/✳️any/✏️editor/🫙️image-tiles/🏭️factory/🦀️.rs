//! 🏭️ The job factory that mounts both image tile commands for a raster app.
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane};
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;

use crate::LOAD_IMAGE_TILES_ACTION;

pub const RASTER_IMAGE_TILES_TOOL_IDS: &[&str] = &["storeImageTiles", LOAD_IMAGE_TILES_ACTION];
/// 📦️ The wire bytes one image tile command may carry.
pub const RASTER_IMAGE_TILES_RAW_BYTES: usize = 65_536;
const OUTPUT_BYTES: usize = 65_536;
const PAYLOAD_SCHEMA: &str = "raster.tool-command.v1";

/// 📜️ The execution contract of both image tile tools.
pub fn raster_image_tiles_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(RASTER_IMAGE_TILES_RAW_BYTES, 4096, 1024, OUTPUT_BYTES, 7500, 64, 1)
}

pub struct RasterImageTilesJobFactory<A: RasterWorkApp> {
    keys: Vec<ToolFactoryKey>,
    app: std::marker::PhantomData<fn() -> A>,
}

impl<A: RasterWorkApp> RasterImageTilesJobFactory<A> {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: RASTER_IMAGE_TILES_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller_id, *id)).collect(), app: std::marker::PhantomData }
    }
}

impl<A: RasterWorkApp> semio_framework::ToolJobFactory for RasterImageTilesJobFactory<A> {
    type Payload = ArtifactRetainedCommandPayload<A>;
    type Job = ArtifactRetainedCommandJob<A>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        raster_image_tiles_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RASTER_IMAGE_TILES_RAW_BYTES, checkpoint_resume: false);
}

impl<A: RasterWorkApp> ArtifactOwnedToolJobFactory for RasterImageTilesJobFactory<A> {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = RASTER_IMAGE_TILES_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: "storeImageTiles", lanes: &[ArtifactToolPublicationLane::HostOnly] }, ArtifactToolPublicationContract { tool_id: LOAD_IMAGE_TILES_ACTION, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}
