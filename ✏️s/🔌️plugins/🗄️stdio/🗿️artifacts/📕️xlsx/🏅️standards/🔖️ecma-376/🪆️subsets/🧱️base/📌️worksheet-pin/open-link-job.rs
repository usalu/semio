//! ⚙️ Publishes a worksheet hyperlink from its funded, still-current original source.

use super::{config::WorksheetPinOwner, control::ViewerPinCommand, open_link::{OpenLinkIntent, WindowSelection, ACTION}, open_link_source::{OpenLinkSourceCursor, OpenLinkSourceStep}, SHEETS_DOMAIN};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_os_kernel as protocol;
use semio_plugin::{app::ArtifactOwnedToolJobContext, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, __job::{OriginalTurnFailure, StepContext}}, ArtifactApp, ArtifactBoundedFirstStepProof, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolPublicationContract, ArtifactToolPublicationLane, Effect, Emit, ErasedToolJob, InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_plugin::plugin_app_close_prelude::{is_external_link, EXTERNAL_LINK_MAX_BYTES};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::effect::run_work;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{marker::PhantomData, mem::size_of};

const RAW_BYTES: usize = 4096;
const STAGE: &str = "xlsx-open-link";
const PREVIEW: &[u8] = r#"{"en":"Checking worksheet link","de":"Arbeitsblattlink wird geprüft"}"#.as_bytes();

#[derive(Default)]
struct OpenLinkWork {
    cursor: Option<OpenLinkSourceCursor>,
    ready: bool,
    selection: Option<WindowSelection>,
}

impl OpenLinkWork {
    fn demand(&self) -> RetirementDemand {
        if self.ready {
            return RetirementDemand { copy_bytes: EXTERNAL_LINK_MAX_BYTES, capacity_bytes: EXTERNAL_LINK_MAX_BYTES, depth: 1, ..Default::default() };
        }
        let copy_bytes = if self.cursor.is_some() { size_of::<usize>() } else { size_of::<Self>() };
        RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }

    fn authenticate<A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand>>(
        input: &ArtifactCommandInputs<'_, A>, intent: &OpenLinkIntent,
    ) -> Option<WindowSelection> {
        let context = input.context?;
        let view = context.view_state.as_deref()?;
        let config = context.window_config.as_ref();
        let pin = config.and_then(|config| config.get::<WorksheetPinOwner>()).and_then(|pin| pin.relationship_id.as_deref());
        let navigator = input.interaction.selection.get(SHEETS_DOMAIN)
            .and_then(|selection| selection.ids.first()).map(String::as_str);
        intent.authenticate_window(
            context.app_instance_id, context.canonical_base_revision, view.window_id.as_deref(),
            view.window_instances.iter().map(|window| (window.id.as_str(), window.window_kind_id.as_str())),
            config.map(|config| config.window_id()), pin, navigator,
        )
    }
}

impl<A> ArtifactCommandWork<A> for OpenLinkWork
where A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand> {
    fn tool_id(&self) -> &'static str { ACTION }

    fn extent(&self, command: &ViewerPinCommand, _: &XlsxSnapshot, _: &protocol::InteractionState, _: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, ViewerPinCommand::OpenLink(_)).then_some(1)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, A>, _: usize) -> Result<RetirementDemand, ValueError> {
        Ok(self.demand())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let ViewerPinCommand::OpenLink(intent) = input.command else { return Err(ValueError::invariant("expected a worksheet link intent").into()); };
        input.snapshot_read.validate_current(input.snapshot, cx)?;
        let demand = self.demand();
        let mut target = None;
        let progressed = run_work(cx, demand, |effect| {
            let result = (|| {
                let ceiling = effect.remaining_work_units()?.min(64);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                if self.cursor.is_none() || self.ready {
                    let selection = Self::authenticate(input, intent).ok_or_else(|| ValueError::invariant("worksheet link view changed").with_retained_progress(progress))?;
                    if self.cursor.is_none() {
                        self.cursor = Some(OpenLinkSourceCursor::new(intent, selection).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))?);
                        self.selection = Some(selection);
                    } else if self.selection != Some(selection) {
                        return Err(ValueError::invariant("worksheet link selection changed").with_retained_progress(progress));
                    }
                }
                let cursor = self.cursor.as_mut().expect("link cursor admitted");
                if self.ready {
                    let link = cursor.target(input.snapshot).filter(|link| is_external_link(link))
                        .ok_or_else(|| ValueError::invariant("worksheet link target was refused").with_retained_progress(progress))?;
                    if effect.actual().is_some() { return Err(ValueError::invariant("worksheet link output recipient is occupied").with_retained_progress(progress)); }
                    *effect.actual() = Some(0);
                    let owned = String::from(link);
                    *effect.actual() = Some(owned.capacity());
                    progress.copied_bytes = link.len();
                    progress.retained_capacity_bytes = owned.capacity();
                    target = Some(owned);
                } else {
                    for unit in 0..ceiling {
                        if unit != 0 && !effect.performed(1)? { break; }
                        if cursor.advance(input.snapshot, intent).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))? == OpenLinkSourceStep::Ready {
                            self.ready = true;
                            break;
                        }
                    }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        Ok(match target {
            Some(url) => ArtifactCommandWorkStep::Complete(Emit::effect(Effect::OpenExternalUrl { url })),
            None if progressed => ArtifactCommandWorkStep::Progress { stage: STAGE, preview: PREVIEW },
            None => ArtifactCommandWorkStep::Pending { stage: STAGE, preview: PREVIEW },
        })
    }
}

/// 🧰️ Owns the viewer's original-source external-link command.
pub struct OpenLinkFactory<A> {
    keys: [ToolFactoryKey; 1],
    owner: PhantomData<fn() -> A>,
}

impl<A> OpenLinkFactory<A> {
    pub fn new(controller: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller, ACTION)], owner: PhantomData }
    }
}

fn contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(RAW_BYTES, 1, 1, 32_768, 7_500)
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand>> ToolJobFactory for OpenLinkFactory<A> {
    type Payload = ArtifactRetainedCommandPayload<A>;
    type Job = ArtifactRetainedCommandJob<A>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "stdio.xlsx.worksheet-open-link.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand>> ArtifactOwnedToolJobFactory for OpenLinkFactory<A> {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = &[ACTION];
    const DOCUMENT_SCHEMA: &'static str = A::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: ACTION, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

pub fn proof<A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand>>(file: &'static str, controller: &'static str) -> ArtifactBoundedFirstStepProof {
    ArtifactBoundedFirstStepProof::new::<A>(file, controller, "OpenLinkFactory", ACTION, A::DOCUMENT_SCHEMA, contract()).with_factory_type::<A, OpenLinkFactory<A>>()
}

pub fn build<A: ArtifactApp<Snapshot = XlsxSnapshot, Command = ViewerPinCommand>>(request: &mut Option<ArtifactOwnedToolJobRequest<A>>, output: &mut Option<ErasedToolJob>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !request.as_ref().is_some_and(|request| request.tool_id == ACTION) { return Ok(false); }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(
        request, output, cx, |command| if matches!(command, ViewerPinCommand::OpenLink(_)) { ACTION } else { "" },
        RAW_BYTES, 1, false, |_| OpenLinkWork::default(),
    )
}
