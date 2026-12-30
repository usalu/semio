//! 🧰️ Registered original-owned tool contract for native IFC beam resize.
use super::beam_resize::ACTION;
use super::beam_resize_work::BeamResizeWork;
use super::{Ifc4x3AnyEditor, Ifc4x3EditCommand, IFC4X3_CONTROLLER, IFC4X3_DOCUMENT_SCHEMA};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{
    ActionArgDef, ActionKind, ArtifactBoundedFirstStepProof, ArtifactEditor, ArtifactOwnedToolJobFactory,
    ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane,
    CommandDefinition, EditorApp, ErasedToolJob, Fault, InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory,
};
use semio_ui_locale::LocalizedLabel;

const RAW: usize = 4096;
const SCHEMA: &str = "https://semio.tech/ifc4x3/resize-rectangular-beam-authority.schema.json";
type App = EditorApp<Ifc4x3AnyEditor>;

pub(super) struct BeamResizeFactory { keys: Vec<ToolFactoryKey> }

fn contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(RAW, 4096, crate::details::details_work_capacity().work_items() as u64, RAW, 7500)
}

impl ToolJobFactory for BeamResizeFactory {
    type Payload = ArtifactRetainedCommandPayload<App>;
    type Job = ArtifactRetainedCommandJob<App>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for BeamResizeFactory {
    type Owner = App;
    const TOOL_IDS: &'static [&'static str] = &[ACTION];
    const DOCUMENT_SCHEMA: &'static str = IFC4X3_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: ACTION, lanes: &[ArtifactToolPublicationLane::Artifact] }];
}

pub(super) fn args() -> Vec<ActionArgDef> {
    let labels = [
        ("length", "Beam length", "Trägerlänge"),
        ("width", "Section width", "Querschnittsbreite"),
        ("height", "Section height", "Querschnittshöhe"),
    ];
    let mut args = vec![
        ActionArgDef::text("entityId", LocalizedLabel::native("Entity", "Entität")).required().hidden(),
        ActionArgDef::text("expectedRevision", LocalizedLabel::native("Revision", "Revision")).required().hidden(),
        ActionArgDef::index("instanceId", LocalizedLabel::native("Instance", "Instanz")).required().hidden(),
    ];
    args.extend(labels.map(|(key, en, de)| ActionArgDef::number(key, LocalizedLabel::native(en, de)).required()));
    args
}

pub(super) fn command() -> CommandDefinition {
    let mut command = CommandDefinition::bounded_catalog(
        ACTION, LocalizedLabel::native("Resize rectangular beam", "Rechteckigen Träger dimensionieren"),
        "document", ActionKind::Mutation,
    ).with_args(args());
    command.in_palette = false;
    command
}

pub(super) fn register(registry: &mut ArtifactToolFactoryRegistry<'_, App>) -> Result<(), Fault> {
    let key = ToolFactoryKey::new(registry.controller_id(), ACTION);
    registry.register(BeamResizeFactory { keys: vec![key] })
}

pub(super) fn proof() -> ArtifactBoundedFirstStepProof {
    ArtifactBoundedFirstStepProof::new::<App>(
        "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/beam-resize-factory.rs",
        IFC4X3_CONTROLLER, "BeamResizeFactory", ACTION, IFC4X3_DOCUMENT_SCHEMA, contract(),
    ).with_factory_type::<App, BeamResizeFactory>()
}

pub(super) fn build(
    request: &mut Option<ArtifactOwnedToolJobRequest<App>>, output: &mut Option<ErasedToolJob>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let owned = request.as_ref().ok_or_else(invalid)?;
    if owned.tool_id != ACTION || !matches!(*owned.command, Ifc4x3EditCommand::ResizeRectangularBeam { .. }) {
        return Err(invalid().into());
    }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(
        request, output, cx, Ifc4x3AnyEditor::command_id, RAW,
        crate::details::details_work_capacity().work_items(), false, |_| BeamResizeWork::default(),
    )
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "beam.factory-command") }
