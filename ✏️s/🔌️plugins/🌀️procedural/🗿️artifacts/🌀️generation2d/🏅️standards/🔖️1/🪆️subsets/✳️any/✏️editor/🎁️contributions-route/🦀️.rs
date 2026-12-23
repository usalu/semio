//! 🎁️ Contributions route of the generation2d editor: the contributions contract, its work and job factory and the factory proofs. See [`super`].

use super::*;

//#region 🧩️ContributionsRoute
/// 🧩️ The host→guest contributions route — the exact twin of generation3d's
/// (`…/🧊️generation3d/…/✏️editor/🦀️.rs`), and for the same reason: the shell's whole
/// `flow.extension` closure is what makes this app's operators resolvable, and it is far too large
/// for the 8 KiB gesture quota the other 21 routes share.
pub const GENERATION2D_CONTRIBUTIONS_TOOL_IDS: &[&str] = &["setContributions"];

const GENERATION2D_CONTRIBUTIONS_PAYLOAD_SCHEMA: &str = "generation.2d.contributions-command.v1";

/// 📐️ The REAL wire ceiling of one contributions push: what the paged command ingress can deliver
/// into this guest at all, and nothing narrower — the same bound, for the same reason, as
/// generation3d's `GENERATION3D_CONTRIBUTIONS_RAW_BYTES`.
///
/// 🧊️ The shell sends the scoped pack WHOLE as page 0 of 1, pack-encoded through
/// `PluginRuntime.performInvocation`, and the shard streams it one 4 KiB page per turn — so the JSON
/// entry point's `PUBLIC_INVOCATION_STRING_BYTES` page run never applies to it. Declaring that
/// string bound (×escape factor + a 4 KiB envelope = 12 288 bytes) here refused the real 62 090-byte
/// push at the tool factory (`tool factory '…/setContributions' rejected 62090 raw bytes before
/// decoding; maximum is 12288`), so the plugin never received its operators (ticket
/// 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP). The one bound that actually binds is
/// `COMMAND_MAXIMUM_BYTES`, the guest's assembled-command ceiling, and the contract reserves per
/// DECLARED extent, never per maximum, so naming it costs nothing.
pub const GENERATION2D_CONTRIBUTIONS_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

pub fn generation2d_contributions_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION2D_CONTRIBUTIONS_RAW_BYTES, GENERATION2D_RETAINED_DECODED_ITEMS, GENERATION2D_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

#[derive(Default)]
pub(super) struct ContributionInvalidation { cursor: u8, changed: bool }

impl ContributionInvalidation {
    fn settle(&mut self, changed: bool) {
        self.changed |= changed;
        self.cursor += 1;
    }
}

/// 🧩️ Installs one contributions page against the app instance's retained session.
pub(super) struct Generation2dContributionsWork {
    pub(super) instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub(super) consumed: bool,
    pub(super) proof_invalidated: bool,
    pub(super) registered: bool,
    pub(super) invalidation: ContributionInvalidation,
}

impl ArtifactCommandWork<EditorApp<Generation2dPlayApp>> for Generation2dContributionsWork {
    fn tool_id(&self) -> &'static str {
        "setContributions"
    }

    fn extent(
        &self,
        command: &Generation2dCommand,
        snapshot: &Generation2dSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation2dPlayApp>>>,
    ) -> Option<usize> {
        generation2d_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.proof_invalidated {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<export_input::ExportEvaluationProof>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() });
        }
        if !self.registered {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() });
        }
        if self.invalidation.cursor < 2 {
            return self.instance_owner.inspect_original::<Generation2dInstanceOperationOwner, _>(|owner| {
                let session = if self.invalidation.cursor == 0 { owner.eval_session.as_ref() } else { owner.generation_session.as_ref() };
                let session = session.ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "generation2d preview session is closing"))?;
                if session.flow_extension_generation() == semio_os_flow::flow_extension_registry_generation() {
                    return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<ContributionInvalidation>() + std::mem::size_of::<Option<u64>>(), depth: 1, ..Default::default() });
                }
                let mut demand = session.next_retirement_admission_demands()?;
                demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<ContributionInvalidation>() + std::mem::size_of::<Option<u64>>()).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "contribution invalidation demand overflow"))?;
                demand.depth = demand.depth.max(1);
                Ok(demand)
            })?.unwrap_or(Ok(Default::default()));
        }
        command_work_step_demands::<EditorApp<Generation2dPlayApp>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if !self.proof_invalidated {
            let copy = std::mem::size_of::<export_input::ExportEvaluationProof>() + std::mem::size_of::<bool>();
            let grant = cx.retained_grant();
            if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "flowEvalProof", preview: b"" });
            }
            let done = self.instance_owner.with_original_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
                cx.consume_fuel(1);
                cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
                owner.export_proof.invalidate();
                Ok(())
            })?;
            self.proof_invalidated = done.is_some();
            return Ok(ArtifactCommandWorkStep::Pending { stage: "flowEvalProof", preview: b"" });
        }
        if self.consumed { return Err(Fault::from("generation2d-contributions-work-repeated").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-invalidation", preview: b"" }); }
        let Generation2dCommand::SetContributions(payload) = input.command else { return Err(Fault::from("generation2d-contributions-route-rejected").into()) };
        if !self.registered {
            let grant = cx.retained_grant();
            let copy = std::mem::size_of::<bool>();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-registration", preview: b"" });
            }
            set_contributions::register(payload)?;
            cx.consume_fuel(1);
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            self.registered = true;
            return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-registration", preview: b"" });
        }
        if self.invalidation.cursor < 2 {
            let grant = cx.retained_grant();
            let state_bytes = std::mem::size_of::<ContributionInvalidation>() + std::mem::size_of::<Option<u64>>();
            if grant.maximum_items < 2 || grant.maximum_copy_bytes < state_bytes || grant.maximum_depth == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-invalidation", preview: b"" });
            }
            let session_grant = semio_framework_value::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - state_bytes, ..grant };
            let cursor = self.invalidation.cursor;
            let result = self.instance_owner.with_original_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
                let (sessions, link) = owner.parts()?;
                let session = if cursor == 0 { sessions.document } else { sessions.generation };
                let Some((result, performed)) = cx.with_original_effect(session_grant, |_, effect| set_contributions::invalidate(session, effect))? else { return Ok(None) };
                cx.consume_work(performed);
                let Some((changed, progress)) = result? else { return Ok(None) };
                cx.consume_retained(progress)?;
                cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: state_bytes, ..Default::default() })?;
                if changed {
                    let target = if cursor == 0 { semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Document } else { semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Generation };
                    link.forget_evaluated(target);
                }
                Ok(Some(changed))
            })?;
            if let Some(Some(changed)) = result { self.invalidation.settle(changed); }
            return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-invalidation", preview: b"" });
        }
        let windows = generation2d_preview_windows(input.context.and_then(|context| context.view_state.as_deref()));
        let unserved = semio_s_artifact_procedural_2d_preview_eval::unserved_kinds(&input.snapshot.host_snapshot);
        let result = self.instance_owner.with_original_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
            let mut emit = Emit::default();
            if self.invalidation.changed {
                owner.owe_attached_previews_carrying(&windows, &unserved, &mut emit, input.operation.retained)?;
            }
            Ok(emit)
        })?;
        let Some(emit) = result else { return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-invalidation", preview: b"" }) };
        self.consumed = true;
        Ok(ArtifactCommandWorkStep::Complete(emit))
    }
}

pub struct Generation2dContributionsJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation2dContributionsJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION2D_CONTRIBUTIONS_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Generation2dContributionsJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Generation2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Generation2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION2D_CONTRIBUTIONS_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation2d_contributions_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION2D_CONTRIBUTIONS_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for Generation2dContributionsJobFactory {
    type Owner = EditorApp<Generation2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GENERATION2D_CONTRIBUTIONS_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_2D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

pub(super) struct Generation2dBoundedCommandJobFactoryProofs;

impl Generation2dBoundedCommandJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#editor",
        artifact_schema: "generation.2d",
        factory: "Generation2dBoundedCommandJobFactory",
        factory_type: Generation2dBoundedCommandJobFactory,
        contract: generation2d_bounded_contract(),
        tools: [
            "nodeGraphViewport",
            "setShowMode",
            "setActiveExample",
            "generate",
            "canvasPointerDown",
            "canvasPointerMove",
            "canvasPointerUp",
            "canvasWheel",
            "addGeneration",
            "removeGeneration",
            "renameGeneration",
            "updateGenerationValues",
            "selectGeneration",
            "flowDrawTextResolve",
            "flowDrawTextScan",
            "moveMediaNode",
            "addWidget",
            "removeWidget",
            "connectMediaPorts",
            "reorganize",
            "setEvalOutputs",
            "exportDocument",
            "importDrawingRequest",
        ]
    }
}

pub(super) struct Generation2dFlowEvalJobFactoryProofs;

impl Generation2dFlowEvalJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#editor",
        artifact_schema: "generation.2d",
        factory: "Generation2dFlowEvalJobFactory",
        factory_type: Generation2dFlowEvalJobFactory,
        contract: generation2d_flow_eval_contract(),
        tools: ["flowEvalTick", "flowEvalResolve"]
    }
}

pub(super) struct Generation2dGraphEditJobFactoryProofs;

impl Generation2dGraphEditJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#editor",
        artifact_schema: "generation.2d",
        factory: "Generation2dGraphEditJobFactory",
        factory_type: Generation2dGraphEditJobFactory,
        contract: generation2d_graph_edit_contract(),
        tools: ["nodeGraphEdit"]
    }
}

pub(super) struct Generation2dContributionsJobFactoryProofs;

impl Generation2dContributionsJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation2d@1/*#editor",
        artifact_schema: "generation.2d",
        factory: "Generation2dContributionsJobFactory",
        factory_type: Generation2dContributionsJobFactory,
        contract: generation2d_contributions_contract(),
        tools: ["setContributions"]
    }
}
//#endregion 🧩️ContributionsRoute

pub(super) fn generation2d_bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    let mut proofs = Generation2dBoundedCommandJobFactoryProofs::bounded_first_step_tool_proofs();
    proofs.extend(Generation2dFlowEvalJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs.extend(Generation2dGraphEditJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs.extend(Generation2dContributionsJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs.extend(Generation2dDrawingImportJobFactoryProofs::proofs());
    proofs
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
