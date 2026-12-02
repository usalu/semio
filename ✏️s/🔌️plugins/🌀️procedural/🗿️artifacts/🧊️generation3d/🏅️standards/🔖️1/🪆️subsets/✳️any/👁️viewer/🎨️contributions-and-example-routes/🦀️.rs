//! 🎨️ Contributions and example routes: the contributions contract, work and job factory and the example contract, job factory and proofs. See [`super`].

use super::*;

//#region 🧩️ContributionsRoute
/// 🧩️ The host→guest contributions route on the READ-ONLY surface. The viewer's preview window
/// evaluates its geometry through the SAME addressed `flowEvalTick` chain the sibling surface runs
/// (`🧵️preview-eval`), whose `evaluate`/`tessellate` hops are answered by the contributed brep and
/// math extensions — so it needs exactly the same contributed operators. The registry it installs
/// into is process-wide, but a session that only ever opens this app is never handed the sibling
/// surface's own route, which is why this one exists
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub(super) const GENERATION3D_VIEW_CONTRIBUTIONS_TOOL_IDS: &[&str] = &["setContributions"];

const GENERATION3D_VIEW_CONTRIBUTIONS_PAYLOAD_SCHEMA: &str = "generation.3d.view-contributions-command.v1";

/// 📐️ The REAL wire ceiling of one contributions page: the framework's own public-invocation string
/// bound — which no tool contract can widen, because `validate_public_json_envelope` runs before the
/// addressed tool's contract — at its worst-case escaped width, plus the addressed envelope.
/// 📐️ The viewer's own contributions ceiling — the same one the editor route declares, and for the
/// same reason: the pack crosses whole over the paged command ingress, so the bound is what that
/// ingress can assemble, not the JSON entry point's body cap.
pub(super) const GENERATION3D_VIEW_CONTRIBUTIONS_RAW_BYTES: usize = semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

fn generation3d_view_contributions_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION3D_VIEW_CONTRIBUTIONS_RAW_BYTES, 32, 32, 16_384, 7_500)
}

fn register_contributions_once(registered: &mut bool, payload: &set_contributions::SetContributions) -> Result<(), Fault> {
    if !*registered {
        set_contributions::register(payload)?;
        *registered = true;
    }
    Ok(())
}

/// 🧩️ Installs one contributions page. Publishes nothing at all — not even the config lane every
/// other viewer tool writes.
pub(super) struct Generation3dViewContributionsWork {
    pub(super) instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub(super) consumed: bool,
    pub(super) registered: bool,
}

impl ArtifactCommandWork<ViewerApp<Generation3dViewer>> for Generation3dViewContributionsWork {
    fn tool_id(&self) -> &'static str {
        "setContributions"
    }

    fn extent(
        &self,
        command: &Generation3dViewCommand,
        snapshot: &Generation3dSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<Generation3dViewer>>>,
    ) -> Option<usize> {
        generation3d_view_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, ViewerApp<Generation3dViewer>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        command_work_step_demands::<ViewerApp<Generation3dViewer>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, ViewerApp<Generation3dViewer>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<ViewerApp<Generation3dViewer>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(Fault::from("generation3d-view-contributions-work-repeated"));
        }
        self.consumed = true;
        let Generation3dViewCommand::SetContributions(payload) = input.command else {
            return Err(Fault::from("generation3d-view-contributions-route-rejected"));
        };
        let windows = generation3d_view_preview_windows(input.context.and_then(|context| context.view_state.as_deref()));
        register_contributions_once(&mut self.registered, payload)?;
        let mut emit = Emit::default();
        let mut pending = false;
        self.instance_owner.with_mut::<Generation3dViewInstanceOperationOwner, _>(|owner| {
            let grant = cx.retained_grant();
            let invalidated = owner.with_session(|session| -> Result<Option<bool>, Fault> {
                let Some((outcome, _)) = cx.with_original_effect(grant, |_, effect| set_contributions::invalidate(session, effect)).map_err(|error| Fault::from(error.to_string()))? else { return Ok(None) };
                outcome
            })??;
            match invalidated {
                None => pending = true,
                Some(true) => {
                    let viewed = Generation3dViewedDocument::resolve(input.snapshot, input.config);
                    let unserved = preview_eval::unserved_kinds(&viewed.snapshot().host_snapshot);
                    viewed.retire();
                    owner.owe_attached_previews_carrying(&windows, &unserved, &mut emit, input.operation.retained)?;
                }
                Some(false) => {}
            }
            Ok(())
        })?;
        if pending {
            self.consumed = false;
            return Ok(ArtifactCommandWorkStep::Pending { stage: "contributions-invalidation", preview: b"" });
        }
        Ok(ArtifactCommandWorkStep::Complete(emit))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub(super) struct Generation3dViewContributionsJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation3dViewContributionsJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION3D_VIEW_CONTRIBUTIONS_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Generation3dViewContributionsJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<Generation3dViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<Generation3dViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION3D_VIEW_CONTRIBUTIONS_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation3d_view_contributions_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION3D_VIEW_CONTRIBUTIONS_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Generation3dViewContributionsJobFactory {
    type Owner = ViewerApp<Generation3dViewer>;
    const TOOL_IDS: &'static [&'static str] = GENERATION3D_VIEW_CONTRIBUTIONS_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

pub(super) struct Generation3dViewBoundedCommandJobFactoryProofs;

impl Generation3dViewBoundedCommandJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<Generation3dViewer>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#viewer",
        artifact_schema: "generation.3d",
        factory: "Generation3dViewBoundedCommandJobFactory",
        factory_type: Generation3dViewBoundedCommandJobFactory,
        contract: generation3d_view_bounded_contract(),
        tools: ["setShowMode", "setLodMode", "setCamera", "toggleSun", "setSunAzimuth", "setSunElevation", "setSunIntensity"]
    }
}

pub(super) struct Generation3dViewContributionsJobFactoryProofs;

impl Generation3dViewContributionsJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<Generation3dViewer>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#viewer",
        artifact_schema: "generation.3d",
        factory: "Generation3dViewContributionsJobFactory",
        factory_type: Generation3dViewContributionsJobFactory,
        contract: generation3d_view_contributions_contract(),
        tools: ["setContributions"]
    }
}
//#endregion 🧩️ContributionsRoute

//#region 🎨️ExampleRoute
fn generation3d_view_example_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION3D_VIEW_EXAMPLE_RAW_BYTES, 32, 32, 16_384, 7_500)
}

/// 🎨️ The navbar example picker's own factory. It runs the very same
/// [`Generation3dViewCommandWork`] every window gesture does — so the switch re-arms every attached
/// preview's chain from its own emit, never from a host `refresh-ui` — but it is registered
/// separately because it is an APP-scoped verb, not one this viewer's single window dispatches.
pub(super) struct Generation3dViewExampleJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation3dViewExampleJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION3D_VIEW_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Generation3dViewExampleJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<Generation3dViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<Generation3dViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION3D_VIEW_EXAMPLE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation3d_view_example_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION3D_VIEW_EXAMPLE_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Generation3dViewExampleJobFactory {
    type Owner = ViewerApp<Generation3dViewer>;
    const TOOL_IDS: &'static [&'static str] = GENERATION3D_VIEW_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_3D_SCHEMA;
    /// 🔒️ Still read-only, and this is the row that proves it: loading an example on a viewer is a
    /// CONFIG edit plus an ephemeral presence broadcast. The sibling surface's own
    /// `setActiveExample` names `ArtifactToolPublicationLane::Artifact` here; this one cannot, and
    /// `no_viewer_tool_publishes_on_the_artifact_lane` holds it to that.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Transient] }];
}

pub(super) struct Generation3dViewExampleJobFactoryProofs;

impl Generation3dViewExampleJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<Generation3dViewer>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#viewer",
        artifact_schema: "generation.3d",
        factory: "Generation3dViewExampleJobFactory",
        factory_type: Generation3dViewExampleJobFactory,
        contract: generation3d_view_example_contract(),
        tools: ["setActiveExample"]
    }
}
//#endregion 🎨️ExampleRoute

/// 🧾️ The bounded-command, contributions and example factories' first-step proofs, in registration order.
pub(super) fn generation3d_view_route_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    let mut proofs = Generation3dViewBoundedCommandJobFactoryProofs::bounded_first_step_tool_proofs();
    proofs.extend(Generation3dViewContributionsJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs.extend(Generation3dViewExampleJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs
}


#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn pending_invalidation_does_not_register_a_page_twice() {
        let fixture = include_str!("../../../../../../🧪️tests/🔣️contributions-retry.json");
        let (first, rest) = fixture.split_at(1);
        let (middle, _) = rest.split_at(1);
        let mut first_registered = false;
        let first_page = set_contributions::SetContributions { json: first.into(), page: 0, page_count: 3 };
        register_contributions_once(&mut first_registered, &first_page).expect("first page");
        let mut registered = false;
        let page = set_contributions::SetContributions { json: middle.into(), page: 1, page_count: 3 };
        register_contributions_once(&mut registered, &page).expect("middle page");
        register_contributions_once(&mut registered, &page).expect("pending retry must not duplicate middle page");
        assert_eq!(semio_os_flow::host_flow_extension_contributions_pending_bytes(), 2);
        semio_os_flow::reset_host_flow_extension_contributions_pages();
    }
}
