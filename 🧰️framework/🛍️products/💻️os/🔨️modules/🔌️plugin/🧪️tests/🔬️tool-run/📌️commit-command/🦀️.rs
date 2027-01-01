//! 📌️ The toy's one typed document command: a retained `setCount` commit that settles through the real publication ladder, so a
//! law can move the document under a live run the way a user does.
use super::{SetCount, TestConfig, TestConfigMutation, TestMutation, TestSnapshot, ToyRunApp};
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_value::ValueError;
use semio_plugin_decl_app::tool_contract::{ArtifactBoundedFirstStepProof, ArtifactOwnedToolJobContext, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::Emit;
use semio_plugin_decl_tool_records::{ArtifactToolPublicationContract, ArtifactToolPublicationLane};
use semio_plugin_decl_views::history_view::HistoryView;
use semio_plugin_decl_views::{AppOperationContext, InteractionHoverState, NoDraftMutation};
use semio_plugin_retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin_retained_work::BoundedArtifactCommandWork;

#[path = "🧪️source-probe.rs"]
mod source_probe;

pub const TOY_COMMIT_TOOL: &str = "setCount";
const TOY_COMMIT_SCHEMA: &str = "semio.testkit-tool-run.set-count/v1";
const TOY_COMMIT_RAW_BYTES: usize = 4_096;

fn contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(TOY_COMMIT_RAW_BYTES, 64, 1, 16_384, 7_500)
}

/// 🎮️ The toy's command: one document mutation under the generated tool id its retained factory is proven for.
#[derive(Clone, semio_framework_value::RetireOwned)]
pub struct ToyCommand(pub TestMutation);

impl protocol::OpBinary for ToyCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = &[TOY_COMMIT_TOOL];

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        protocol::OpBinary::encode_op(&self.0)
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        protocol::OpBinary::decode_op(bytes).map(Self)
    }
}

pub fn toy_command_id(_: &ToyCommand) -> &'static str {
    TOY_COMMIT_TOOL
}

fn reduce(command: &ToyCommand, _: &TestSnapshot, _: &TestConfig, _: &HistoryView, _: &semio_os_kernel::InteractionState, _: &InteractionHoverState, _: Option<&ArtifactOwnedToolJobContext<ToyRunApp>>, _: &AppOperationContext) -> Result<Emit<TestMutation, TestConfigMutation, NoDraftMutation>, semio_framework::Fault> {
    Ok(Emit { artifact_mutations: vec![command.0.clone()], ..Default::default() })
}

fn extent(_: &ToyCommand, _: &TestSnapshot, _: &semio_os_kernel::InteractionState) -> Option<usize> {
    Some(1)
}

pub struct ToyCommitFactory {
    keys: Vec<ToolFactoryKey>,
}

impl ToolJobFactory for ToyCommitFactory {
    type Payload = ArtifactRetainedCommandPayload<ToyRunApp>;
    type Job = ArtifactRetainedCommandJob<ToyRunApp>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        TOY_COMMIT_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        contract()
    }

    semio_plugin_retained_command::retained_command_factory_admission!(maximum_raw_bytes: TOY_COMMIT_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for ToyCommitFactory {
    type Owner = ToyRunApp;
    const TOOL_IDS: &'static [&'static str] = &[TOY_COMMIT_TOOL];
    const DOCUMENT_SCHEMA: &'static str = ToyRunApp::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: TOY_COMMIT_TOOL, lanes: &[ArtifactToolPublicationLane::Artifact] }];
}

pub fn proofs() -> Vec<ArtifactBoundedFirstStepProof> {
    vec![ArtifactBoundedFirstStepProof::new::<ToyRunApp>(file!(), ToyRunApp::APP_ID, "ToyCommitFactory", TOY_COMMIT_TOOL, ToyRunApp::DOCUMENT_SCHEMA, contract()).with_factory_type::<ToyRunApp, ToyCommitFactory>()]
}

pub fn register(registry: &mut ArtifactToolFactoryRegistry<'_, ToyRunApp>) -> Result<(), semio_framework::Fault> {
    let keys = vec![ToolFactoryKey::new(registry.controller_id(), TOY_COMMIT_TOOL)];
    registry.register(ToyCommitFactory { keys })
}

pub fn build(request: &mut Option<ArtifactOwnedToolJobRequest<ToyRunApp>>, output: &mut Option<semio_framework::ErasedToolJob>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if original.tool_id != TOY_COMMIT_TOOL {
        return Ok(false);
    }
    semio_plugin_retained_command::producer::admit_retained_tool_producer(request, output, cx, toy_command_id, TOY_COMMIT_RAW_BYTES, 1, false, |_| source_probe::ToySourceProbe::new(BoundedArtifactCommandWork::new(TOY_COMMIT_TOOL, reduce, extent)))
}
