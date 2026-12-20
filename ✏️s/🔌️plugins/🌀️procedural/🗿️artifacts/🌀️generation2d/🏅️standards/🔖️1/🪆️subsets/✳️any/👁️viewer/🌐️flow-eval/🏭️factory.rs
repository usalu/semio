//! 🏭️ Retained producer and bounded factories for the 2D viewer preview chain.

use super::{work::ViewerFlowWork, Generation2dViewCommand};
use super::super::Generation2dViewer;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, ArtifactRetainedWorkCapacity};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolPublicationContract, ArtifactToolPublicationLane, ViewerApp};

type Owner = ViewerApp<Generation2dViewer>;
pub const VIEW_FLOW_TOOL_IDS: &[&str] = &["flowEvalTick", "flowEvalResolve"];
pub const VIEW_CONTRIBUTION_TOOL_IDS: &[&str] = &["setContributions"];
pub const VIEW_FLOW_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;
pub const VIEW_CONTRIBUTION_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;
const WORK_ITEMS: usize = ArtifactRetainedWorkCapacity::for_invertible_items(32).work_items();
const PAYLOAD_SCHEMA: &str = "generation.2d.viewer-flow-command.v1";

fn flow_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(VIEW_FLOW_RAW_BYTES, 64, WORK_ITEMS as u64, 16_384, 7_500)
}

fn contribution_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(VIEW_CONTRIBUTION_RAW_BYTES, 64, WORK_ITEMS as u64, 16_384, 7_500)
}

/// 🏭️ Admits the bounded flow hop and response tools.
pub struct ViewerFlowJobFactory { keys: Vec<ToolFactoryKey> }
impl ViewerFlowJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: VIEW_FLOW_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller, *id)).collect() } }
}
impl ToolJobFactory for ViewerFlowJobFactory {
    type Payload = ArtifactRetainedCommandPayload<Owner>;
    type Job = ArtifactRetainedCommandJob<Owner>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { flow_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VIEW_FLOW_RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for ViewerFlowJobFactory {
    type Owner = Owner;
    const TOOL_IDS: &'static [&'static str] = VIEW_FLOW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = "generation.2d";
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "flowEvalTick", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "flowEvalResolve", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}

/// 🧩️ Admits the host's catalogue under the paged command wire's full bound.
pub struct ViewerContributionJobFactory { keys: Vec<ToolFactoryKey> }
impl ViewerContributionJobFactory {
    pub fn new(controller: &str) -> Self { Self { keys: VIEW_CONTRIBUTION_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller, *id)).collect() } }
}
impl ToolJobFactory for ViewerContributionJobFactory {
    type Payload = ArtifactRetainedCommandPayload<Owner>;
    type Job = ArtifactRetainedCommandJob<Owner>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contribution_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VIEW_CONTRIBUTION_RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for ViewerContributionJobFactory {
    type Owner = Owner;
    const TOOL_IDS: &'static [&'static str] = VIEW_CONTRIBUTION_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = "generation.2d";
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

/// 🎟️ Admits one matching typed command to its retained viewer work.
pub fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<Owner>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer retained producer request is absent"))?;
    let tool_id = original.command.command_id();
    if !VIEW_FLOW_TOOL_IDS.contains(&tool_id) && !VIEW_CONTRIBUTION_TOOL_IDS.contains(&tool_id) { return Ok(false); }
    if tool_id != original.tool_id { return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer command does not match its registered tool").into()); }
    let maximum = if VIEW_CONTRIBUTION_TOOL_IDS.contains(&tool_id) { VIEW_CONTRIBUTION_RAW_BYTES } else { VIEW_FLOW_RAW_BYTES };
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Generation2dViewCommand::command_id, maximum, WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<Owner>> {
        Box::new(ViewerFlowWork { tool_id, owner: request.instance_operation_owner.clone(), receiver: None, registered: false, consumed: false, closing: false })
    })
}

struct ViewerFlowProofs;
impl ViewerFlowProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: Owner,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#viewer",
        artifact_schema: "generation.2d",
        factory: "ViewerFlowJobFactory",
        factory_type: ViewerFlowJobFactory,
        contract: flow_contract(),
        tools: ["flowEvalTick", "flowEvalResolve"]
    }
}
struct ViewerContributionProofs;
impl ViewerContributionProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: Owner,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#viewer",
        artifact_schema: "generation.2d",
        factory: "ViewerContributionJobFactory",
        factory_type: ViewerContributionJobFactory,
        contract: contribution_contract(),
        tools: ["setContributions"]
    }
}

/// 🧾️ Returns both factory proof sets in registration order.
pub fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    let mut proofs = ViewerFlowProofs::bounded_first_step_tool_proofs();
    proofs.extend(ViewerContributionProofs::bounded_first_step_tool_proofs());
    proofs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_routes_match_shared_fixture() {
        let fixture = semio_framework_pack_json::parse(include_str!("🧪️tests/🧫️factory.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for (key, expected) in [("control", VIEW_FLOW_TOOL_IDS), ("contributions", VIEW_CONTRIBUTION_TOOL_IDS)] {
            let rows = fixture.get(key).unwrap().as_array().unwrap();
            assert_eq!(rows.iter().map(|row| row.as_str().unwrap()).collect::<Vec<_>>(), expected);
        }
    }
}
