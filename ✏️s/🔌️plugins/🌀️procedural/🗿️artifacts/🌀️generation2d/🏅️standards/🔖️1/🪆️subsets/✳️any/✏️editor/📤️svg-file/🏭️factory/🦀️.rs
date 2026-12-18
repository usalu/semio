//! 🏭️ Registration for the checked Generation 2D SVG file job.

use semio_plugin::retained_command::__action_bus::{ToolFactoryKey, ToolJobFactory};
use semio_plugin::{ArtifactApp, ArtifactOutputChunks, ArtifactOwnedToolJobFactory, ArtifactReservedToolJob, ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, InteractiveJobClassification, ToolExecutionContract};

use super::super::Generation2dPlayApp;
use super::pages::TOOL;

type Owner = EditorApp<Generation2dPlayApp>;

pub(in super::super) struct SvgFileFactory([ToolFactoryKey; 1]);

impl SvgFileFactory {
    /// 🎟️ Binds the SVG export tool to its Generation 2D controller.
    pub(in super::super) fn new(controller: &str) -> Self {
        Self([ToolFactoryKey::new(controller, TOOL)])
    }
}

impl ToolJobFactory for SvgFileFactory {
    type Payload = ArtifactReservedToolJob;
    type Job = ArtifactReservedToolJob;

    fn keys(&self) -> &[ToolFactoryKey] { &self.0 }
    fn payload_schema_id(&self) -> &str { "procedural.generation2d.svg-export.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(4_096, 4_096, 4_096, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, 2_000, 64, 1)
    }

    semio_plugin::retained_command::reserved_tool_job_factory_admission!();
}

impl ArtifactOwnedToolJobFactory for SvgFileFactory {
    type Owner = Owner;
    const TOOL_IDS: &'static [&'static str] = &[TOOL];
    const DOCUMENT_SCHEMA: &'static str = Owner::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: TOOL, lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}
