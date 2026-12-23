//! 🔺️ Preview tessellate route: the retained work, job factory and proof that receive one geometry kernel answer. See [`super`].

use super::*;
use semio_os_flow_preview::PreviewTessellateReceive;
use semio_s_artifact_flow_flow_editor_retained::FlowInstanceOperationOwner;

//#region 🔺️PreviewTessellateRoute
pub const FLOW_TESSELLATE_TOOL_IDS: &[&str] = &["flowTessellateResolve"];

const FLOW_TESSELLATE_PAYLOAD_SCHEMA: &str = "flow.tessellate-reply.v1";

/// 📐️ One mesh answer crosses whole, up to the paged command ingress's assembled-command bound.
pub(super) const FLOW_TESSELLATE_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

fn flow_tessellate_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::resumable(FLOW_TESSELLATE_RAW_BYTES, 256, 1, 16_384, 7_500, 1, 1)
}

/// 🧵️ Folds one moved mesh answer into the app instance's evaluation session and repaints the preview.
pub struct FlowTessellateWork {
    instance_owner: Option<semio_plugin::ArtifactInstanceOperationOwnerHandle>,
    instance_retirement: Option<semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement>,
    receive: PreviewTessellateReceive,
    completed: bool,
    closing: bool,
}

impl FlowTessellateWork {
    pub fn new(instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { instance_owner: Some(instance_owner), instance_retirement: None, receive: PreviewTessellateReceive::new(), completed: false, closing: false }
    }

    fn close_demands(&self, copy: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.receive.terminal_is_empty() {
            return self.receive.close_demands(copy);
        }
        if let Some(owner) = self.instance_retirement.as_ref() {
            let mut demand = owner.demands(copy)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "original preview alias depth overflow"))?;
            return Ok(demand);
        }
        Ok(if self.instance_owner.is_some() { semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement::constructor_demands() } else { Default::default() })
    }
}

impl ArtifactCommandWork<semio_plugin::EditorApp<FlowPlayApp>> for FlowTessellateWork {
    fn tool_id(&self) -> &'static str {
        "flowTessellateResolve"
    }

    fn extent(
        &self,
        command: &FlowCommand,
        _snapshot: &FlowSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<FlowPlayApp>>>,
    ) -> Option<usize> {
        (!self.closing && !self.completed && matches!(command, FlowCommand::FlowTessellateResolve(payload) if !payload.window_id.is_empty())).then_some(1)
    }

    fn receive_original_command(&mut self, command: &mut FlowCommand, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let FlowCommand::FlowTessellateResolve(payload) = command else {
            return Ok(true);
        };
        self.receive.configure_scope([Some(FLOW_PLAY_BODY_PREVIEW), Some(FLOW_PLAY_BODY_MAIN)], [None, None]);
        self.receive.receive(payload, cx)
    }

    fn work_demands(&self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<FlowPlayApp>>, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let FlowCommand::FlowTessellateResolve(payload) = input.command else {
            return Ok(Default::default());
        };
        let Some(owner) = self.instance_owner.as_ref() else {
            return Ok(Default::default());
        };
        owner.inspect_original::<FlowInstanceOperationOwner, _>(|owner| owner.session().map_or_else(|| Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "original preview session is closing")), |session| self.receive.demands(payload, session, maximum_copy_bytes)))?.unwrap_or(Ok(Default::default()))
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<FlowPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<semio_plugin::EditorApp<FlowPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let FlowCommand::FlowTessellateResolve(payload) = input.command else {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original preview reply changed its command").into());
        };
        if self.completed || self.closing {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "original preview command work is terminal").into());
        }
        if !self.receive.is_folded() {
            let owner = self.instance_owner.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original preview instance owner is absent"))?;
            let receive = &mut self.receive;
            owner.with_original_mut::<FlowInstanceOperationOwner, _>(|instance| instance.with_original_session(|session| receive.step(payload, session, cx)))?;
        } else if let Some(ui_scope) = self.receive.publish_scope(cx)? {
            self.completed = true;
            return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope, ..Default::default() }));
        }
        Ok(ArtifactCommandWorkStep::Progress { stage: "previewReceive", preview: br#"{"en":"Receiving preview geometry","de":"Vorschaugeometrie wird empfangen"}"# })
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.receive.begin_close();
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(copy)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.depth)
    }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep as Step;
        if !self.receive.terminal_is_empty() {
            return self.receive.close_step(cx).map(|step| match step {
                Step::Complete { progress } => Step::Pending { progress },
                step => step,
            });
        }
        semio_framework_job::close_original_nested_step(cx, |cx, grant| {
            use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep};
            if !self.closing || grant.maximum_items == 0 {
                return Ok(Step::Blocked);
            }
            let demand = match self.close_demands(grant.maximum_copy_bytes) {
                Ok(demand) => demand,
                Err(error) => return Err(semio_framework_job::OriginalTurnFailure::debit_original(error, cx)),
            };
            if grant.maximum_depth < demand.depth {
                return Err(semio_framework_job::OriginalTurnFailure::debit_original(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "interactive job close exceeds its admitted depth"), cx));
            }
            if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
                return Ok(Step::Pending { progress: Default::default() });
            }
            if let Some(original) = self.instance_owner.take() {
                self.instance_retirement = Some(semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement::new(original));
                return Ok(Step::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
            }
            if let Some(owner) = self.instance_retirement.as_mut() {
                let grant = semio_framework_value::RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
                let result = owner.step(cx, grant);
                if owner.terminal_is_empty() {
                    self.instance_retirement = None;
                }
                return Ok(match result {
                    Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => if self.terminal_is_empty() { Step::Complete { progress } } else { Step::Pending { progress } },
                    Err(fault) => return Err(semio_framework_job::OriginalTurnFailure::from(fault.debit_original(cx))),
                });
            }
            Ok(Step::Complete { progress: Default::default() })
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.instance_owner.is_none() && self.instance_retirement.is_none() && self.receive.terminal_is_empty()
    }
}

pub struct FlowTessellateJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl FlowTessellateJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: FLOW_TESSELLATE_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for FlowTessellateJobFactory {
    type Payload = ArtifactRetainedCommandPayload<semio_plugin::EditorApp<FlowPlayApp>>;
    type Job = ArtifactRetainedCommandJob<semio_plugin::EditorApp<FlowPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        FLOW_TESSELLATE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        flow_tessellate_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FLOW_TESSELLATE_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for FlowTessellateJobFactory {
    type Owner = semio_plugin::EditorApp<FlowPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FLOW_TESSELLATE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = FLOW_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] =
        &[semio_plugin::ArtifactToolPublicationContract { tool_id: "flowTessellateResolve", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }];
}

pub(super) struct FlowTessellateJobFactoryProofs;

impl FlowTessellateJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<FlowPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.flow.flow@1/*#editor",
        artifact_schema: "s.flow.flow",
        factory: "FlowTessellateJobFactory",
        factory_type: FlowTessellateJobFactory,
        contract: flow_tessellate_contract(),
        tools: ["flowTessellateResolve"]
    }

    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }
}
//#endregion 🔺️PreviewTessellateRoute
