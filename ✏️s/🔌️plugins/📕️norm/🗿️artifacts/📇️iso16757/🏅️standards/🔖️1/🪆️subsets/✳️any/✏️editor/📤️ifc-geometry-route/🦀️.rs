//! 📤️ The host-only retained factory for one selected IFC geometry receipt.
use crate::{Iso16757Command, Iso16757PlayApp, DOCUMENT_SCHEMA, commands::export_ifc_geometry::{GeometryIfcWork, MAXIMUM_BYTES}};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;
use semio_framework::{ToolFactoryKey, ToolJobFactory};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, InteractiveJobClassification};

pub const TOOL_ID: &str = "exportIfcGeometry";
const PUBLICATION: [ArtifactToolPublicationContract; 1] = [ArtifactToolPublicationContract { tool_id: TOOL_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] }];

/// 🎟️ Bounds each export step and its host-owned output.
pub fn contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 64, 1, MAXIMUM_BYTES, 7_500)
}

/// 🏭️ Owns only the ISO geometry download tool.
pub struct IsoGeometryExportFactory { keys: Vec<ToolFactoryKey> }
impl IsoGeometryExportFactory {
    pub fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, TOOL_ID)] } }
    pub(crate) fn admit(
        request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<EditorApp<Iso16757PlayApp>>>,
        output: &mut Option<semio_plugin::ErasedToolJob>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if let Some(request) = request.as_ref() {
            if !matches!(&*request.command, Iso16757Command::ExportIfcGeometry(_)) {
                return Err(ValueError::invariant("ISO geometry export tool mismatch").into());
            }
        }
        let demand = RetirementDemand { release_bytes: size_of::<GeometryIfcWork>(), depth: 1, ..Default::default() };
        semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
            request, output, cx, Iso16757Command::command_id,
            semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 1, false, demand,
            |_, scope| {
                scope.admit_owner(demand)?;
                Ok((GeometryIfcWork::new(TOOL_ID), RetainedCloneProgress::default()))
            },
        )
    }

}
impl ToolJobFactory for IsoGeometryExportFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<Iso16757PlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<Iso16757PlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { semio_s_plugin_norm_app_surface::NORM_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for IsoGeometryExportFactory {
    type Owner = EditorApp<Iso16757PlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &PUBLICATION;
}
