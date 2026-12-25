//! 🧵️ Retained command route of the WFC bitmap editor: the bounded publication contracts, the command work and the job factories. See [`super`].

use super::*;
use std::mem::size_of;

//#region 🧵️RetainedCommands
/// 🧬️ The payload schema id every bitmap retained command job is admitted under.
const BITMAP_RETAINED_COMMAND_SCHEMA: &str = "s.wfc.bitmap/v1.tool-command.v1";

/// 🎒️ Wire ceiling for one bitmap tool dispatch. The largest payload is a `set-input-pixels` region
/// covering the schema maximum 512 × 512 pixels or one opened picture file, plus a bounded command envelope.
pub(super) const BITMAP_RETAINED_RAW_BYTES: usize = media::BITMAP_FILE_PAYLOAD_BYTES + 16_384;

/// 📬️ The batch envelope allows 64 bytes per forward and inverse pin plus its frame.
pub(super) const BITMAP_MUTATION_OUTPUT_MAXIMUM_BYTES: usize = pin_solution::BITMAP_MAXIMUM_OUTPUT_CELLS * 128 + 16_384;

/// 🧮️ One semantic solution replacement and its exact restoration occupy two staged rows.
pub(super) const BITMAP_RETAINED_WORK_ITEMS: usize = 4_096;

/// 🚦️ Per-tool publication lanes, read straight off each command's own emit.
const BITMAP_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    artifact_route("change-seed"),
    artifact_route("change-solver"),
    artifact_route("resize-input"),
    artifact_route("set-input-pixels"),
    artifact_route("add-palette-color"),
    artifact_route("change-palette-color"),
    artifact_route("remove-palette-color"),
    artifact_route("resize-output"),
    artifact_route("change-model"),
    artifact_route("pin-cells"),
    artifact_route("pin-candidate-1"),
    artifact_route("pin-candidate-2"),
    artifact_route("pin-candidate-3"),
    artifact_route("pin-candidate-4"),
    artifact_route("pin-candidate-5"),
    artifact_route("pin-candidate-6"),
    artifact_route("pin-candidate-7"),
    artifact_route("pin-candidate-8"),
    artifact_route("pin-candidate-9"),
    artifact_route("restrict-cells"),
    artifact_route("release-cells"),
    artifact_route("keep-preview"),
    window_config_route("collapse-selected"),
    interaction_route("select-left"),
    interaction_route("select-right"),
    interaction_route("select-up"),
    interaction_route("select-down"),
    interaction_route("extend-left"),
    interaction_route("extend-right"),
    interaction_route("extend-up"),
    interaction_route("extend-down"),
    interaction_route("select-all-cells"),
    window_config_route("set-active-color"),
    brush_route("paint-stroke"),
    ArtifactToolPublicationContract { tool_id: "solve", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "commit-fill-solve", lanes: &[ArtifactToolPublicationLane::Transient] },
    artifact_route("setActiveExample"),
    pointer_route("canvasPointerDown"),
    brush_route("canvasPointerMove"),
    release_route("canvasPointerUp"),
    host_only_route("canvasDoubleClick"),
    window_config_route("setCamera"),
    window_config_route("pick-color"),
    artifact_route("fill-region"),
    host_only_route("exportMedia"),
    host_only_route("loadMediaRequest"),
    artifact_route("importMediaFile"),
];

const fn artifact_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] }
}

const fn window_config_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::WindowConfig] }
}

const fn brush_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] }
}

const fn pointer_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::Interaction] }
}

const fn release_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::Interaction] }
}

const fn interaction_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Interaction] }
}

const fn host_only_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::HostOnly] }
}

fn bitmap_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(BITMAP_RETAINED_RAW_BYTES, BITMAP_RETAINED_WORK_ITEMS, pin_solution::BITMAP_PIN_WORK_UNITS_PER_TURN as u64, BITMAP_MUTATION_OUTPUT_MAXIMUM_BYTES, 7_500)
}

/// 🧷️ Whether a keep turns a whole solve into the pins of the whole output, which the budgeted cursor materializes.
fn keeps_everything(command: &BitmapEditorCommand, snapshot: &BitmapSnapshot, interaction: &protocol::InteractionState, transient: Option<&BitmapTransient>) -> bool {
    let BitmapEditorCommand::KeepPreview { cells, pixels, contradiction } = command else { return false };
    if !cells.is_empty() || !snapshot.restricted.is_empty() {
        return false;
    }
    match pixels {
        Some(_) => true,
        None => !*contradiction && interaction.selection.get(interaction::DOMAIN).is_none_or(|selection| interaction::selected_pixels(snapshot, Some(selection)).is_empty()) && transient.is_some_and(|transient| transient.output_decided.is_none() && transient.output_pixels.is_some()),
    }
}

/// 👁️ What a live run of this document revision shows as decided, which keep preview then pins and an export writes.
fn live_assignment(input: &ArtifactCommandInputs<'_, EditorApp<BitmapEditor>>) -> Option<Vec<Option<u32>>> {
    let (BitmapEditorCommand::KeepPreview { pixels: None, contradiction: false, .. } | BitmapEditorCommand::ExportMedia { .. }) = input.command else { return None };
    crate::editor::bitmap::modes::edit::windows::output::kept_assignment(input.context.and_then(|context| context.original_tool_run()), Some(input.operation.canonical_base_revision))
}

/// 🙋️ Solve and Collapse Selected address the one fill run: a searching run takes the request and is resumed, else the
/// next run is planned with it; while a cancelled run is closing they say so.
fn address_the_fill_run(input: &ArtifactCommandInputs<'_, EditorApp<BitmapEditor>>, selection: Option<&protocol::DomainSelection>, mut emit: Emit<BitmapMutation>) -> Result<Emit<BitmapMutation>, Fault> {
    use crate::editor::bitmap::modes::edit::tools::fill;
    let run = input.context.and_then(|context| context.original_tool_run()).filter(|run| run.tool_id == fill::TOOL_ID);
    if run.is_some_and(|run| run.state == semio_framework_tool_run::ToolRunState::Aborting) {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.solve.closing"), "wfc.bitmap.solve.closing"));
    }
    let scope: Option<Vec<u32>> = match input.command {
        BitmapEditorCommand::CollapseSelected { cells } => Some(interaction::addressed_cells(input.snapshot, cells, selection).into_iter().map(|cell| cell.y * input.snapshot.output.width + cell.x).collect()),
        _ => None,
    };
    if fill::BitmapFillAsks::ask(input.operation.app_instance_id, scope.clone()) {
        emit.effects = vec![fill::resume_effect()];
    } else {
        fill::BitmapFillAsks::plan(input.operation.app_instance_id, scope);
    }
    Ok(emit)
}

/// 🧵️ The one retained work every bitmap verb rides. `Solve` is the only arm that answers
/// `CompleteWithEphemeral`: it runs the artifact's own headless inference adapter and hands the
/// collapse to the transient lane the output window renders from.
pub(super) struct BitmapCommandWork {
    pub(super) tool_id: &'static str,
    pub(super) consumed: bool,
    pin: Option<pin_solution::BitmapPinCursor>,
    remnant: Option<semio_framework_value::retirement::controlled::ControlledRetirement<pin_solution::BitmapPinCursor>>,
    closing: bool,
    announced: bool,
}

impl BitmapCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, consumed: false, pin: None, remnant: None, closing: false, announced: false } }

    fn pin_step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<BitmapEditor>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<BitmapEditor>>, semio_framework_job::OriginalTurnFailure> {
        if cx.is_cancelled() || cx.fuel_exhausted() || cx.deadline_exceeded() { return Ok(ArtifactCommandWorkStep::Pending { stage: "bitmap-pin-yield", preview: b"" }); }
        if self.consumed { return Err(Fault::from("wfc-bitmap-retained-work-repeated").into()); }
        if bitmap_command_id(input.command) != self.tool_id { return Err(Fault::from("wfc-bitmap-retained-route-mismatch").into()); }
        let pixels = match input.command {
            BitmapEditorCommand::KeepPreview { contradiction: true, .. } => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.solution.contradiction"), "wfc.bitmap.solution.contradiction").into()),
            BitmapEditorCommand::KeepPreview { pixels: Some(pixels), .. } => pixels.as_str(),
            BitmapEditorCommand::KeepPreview { .. } => {
                let context = input.context.ok_or_else(|| pin_solution::preview_fault("unavailable"))?;
                if self.pin.is_none() {
                    pin_solution::preview_pixels(input.snapshot, context.transient.as_ref(), &context.canonical_base_revision)?
                } else { context.transient.output_pixels.as_deref().expect("captured preview") }
            }
            _ => return Err(Fault::from("wfc-bitmap-retained-route-mismatch").into()),
        };
        if self.pin.is_none() {
            let cells = pin_solution::pin_cells(input.snapshot).ok_or_else(|| Fault::from("wfc-bitmap-output-capacity"))?;
            if pixels.len() != cells.div_ceil(3) * 4 { return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.solution.pixels-invalid"), "wfc.bitmap.solution.pixels-invalid").into()); }
            self.pin = Some(pin_solution::BitmapPinCursor::new(cells));
        }
        if cx.is_cancelled() { return Ok(ArtifactCommandWorkStep::Pending { stage: "bitmap-pin-cancel", preview: b"" }); }
        let mut grant = cx.retained_grant();
        if self.pin.as_ref().is_some_and(pin_solution::BitmapPinCursor::ready_to_publish) && (cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_capacity_bytes < size_of::<BitmapMutation>() || grant.maximum_copy_bytes < size_of::<BitmapMutation>()) { return Ok(ArtifactCommandWorkStep::Pending { stage: "bitmap-pin-publication", preview: b"" }); }
        grant.maximum_items = grant.maximum_items.min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
        let (mutations, progress) = self.pin.as_mut().expect("pin workspace").advance(input.snapshot, pixels, grant)?;
        cx.consume_retained(progress)?;
        cx.consume_fuel(progress.copied_items.max(1) as u64);
        match mutations {
            Some(pins) => {
                self.consumed = true;
                if pins.is_empty() { return Ok(ArtifactCommandWorkStep::Complete(Emit::default())); }
                let mut mutations = Vec::with_capacity(1);
                mutations.extend(pin_solution::solution_change(input.snapshot, &pins));
                cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<BitmapMutation>(), retained_capacity_bytes: mutations.capacity() * size_of::<BitmapMutation>(), ..Default::default() })?;
                cx.consume_fuel(1);
                Ok(ArtifactCommandWorkStep::Complete(Emit::mutations(mutations)))
            }
            None => Ok(ArtifactCommandWorkStep::Progress { stage: "bitmap-pin-materialize", preview: b"{\"en\":\"Preparing output pins\",\"de\":\"Ausgabeanheftungen vorbereiten\"}" }),
        }
    }
}

impl ArtifactCommandWork<EditorApp<BitmapEditor>> for BitmapCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &BitmapEditorCommand,
        snapshot: &BitmapSnapshot,
        interaction: &protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<BitmapEditor>>>,
    ) -> Option<usize> {
        match command {
            command if keeps_everything(command, snapshot, interaction, context.map(|context| context.transient.as_ref())) => pin_solution::pin_work_items(snapshot),
            BitmapEditorCommand::ImportMediaFile { .. } => Some(2),
            _ => BITMAP_TOOL_IDS.contains(&bitmap_command_id(command)).then_some(1),
        }
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, EditorApp<BitmapEditor>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let mut demand = if self.pin.is_some() || keeps_everything(input.command, input.snapshot, input.interaction, input.context.map(|context| context.transient.as_ref())) && live_assignment(input).is_none() { self.pin.as_ref().map_or(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }, pin_solution::BitmapPinCursor::demands) } else { semio_framework_value::RetirementDemand { depth: 1, ..Default::default() } };
        if self.pin.as_ref().is_some_and(pin_solution::BitmapPinCursor::ready_to_publish) { demand.capacity_bytes += size_of::<BitmapMutation>(); demand.copy_bytes += size_of::<BitmapMutation>(); }
        Ok(demand)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<BitmapEditor>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<BitmapEditor>>, semio_framework_job::OriginalTurnFailure> {
        if self.pin.is_some() || keeps_everything(input.command, input.snapshot, input.interaction, input.context.map(|context| context.transient.as_ref())) && live_assignment(input).is_none() { return self.pin_step(input, cx); }
        if matches!(input.command, BitmapEditorCommand::ImportMediaFile { .. }) && !self.announced {
            self.announced = true;
            return Ok(ArtifactCommandWorkStep::Progress { stage: "bitmap-import-decode", preview: b"{\"en\":\"Reading the file\",\"de\":\"Datei wird gelesen\"}" });
        }
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(Fault::from("wfc-bitmap-retained-work-repeated"));
        }
        self.consumed = true;
        if bitmap_command_id(input.command) != self.tool_id {
            return Err(Fault::from("wfc-bitmap-retained-route-mismatch"));
        }
        if let BitmapEditorCommand::CommitFillSolve { source_revision, .. } = input.command {
            if !pin_solution::completion_matches(source_revision, Some(&input.operation.canonical_base_revision)) { return Ok(ArtifactCommandWorkStep::Complete(Emit::default())); }
        }
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
        let view_state = input.context.and_then(|context| context.view_state.as_deref());
        let selection = input.interaction.selection.get(interaction::DOMAIN);
        if let Some(emit) = BitmapEditor::surface_click(input.command, &doc, &cfg, view_state, selection)? {
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        if let BitmapEditorCommand::KeepPreview { cells, pixels: None, contradiction: false } = input.command {
            let shown = match live_assignment(input) {
                Some(live) => live,
                None => {
                    let context = input.context.ok_or_else(|| pin_solution::preview_fault("unavailable"))?;
                    let pixels = pin_solution::preview_pixels(input.snapshot, context.transient.as_ref(), &context.canonical_base_revision)?;
                    pin_solution::solved_colors(input.snapshot, pixels, context.transient.output_decided.as_deref())?
                }
            };
            let addressed = interaction::addressed_cells(input.snapshot, cells, selection);
            return Ok(ArtifactCommandWorkStep::Complete(Emit::mutations(hand::keep(input.snapshot, (!addressed.is_empty()).then_some(addressed.as_slice()), &shown).map_err(pin_solution::excluded_fault)?)));
        }
        if let BitmapEditorCommand::ExportMedia { format } = input.command {
            let shown = match format.as_str() {
                "json" | "txt" => None,
                _ => Some(media::shown_pixels(input.snapshot, live_assignment(input), input.context.map(|context| context.transient.as_ref()), &input.context.map_or(input.operation.canonical_base_revision, |context| context.canonical_base_revision))?),
            };
            return Ok(ArtifactCommandWorkStep::Complete(media::export(format, input.snapshot, shown.as_deref(), view_state)?));
        }
        let pointer = input.command.brush_pointer();
        if pointer.is_some() || matches!(input.command, BitmapEditorCommand::PaintStroke { .. }) {
            let detached = semio_plugin::app::GestureSlot::detached();
            let slot = input.context.map_or(&detached, |context| context.gesture());
            let stroke = match &pointer {
                Some(pointer) => BitmapEditor::pointer_stroke(pointer, doc.snapshot, slot.open().is_some()),
                None => Some((input.command.clone(), false)),
            };
            let Some((stroke, interrupt)) = stroke else { return Ok(ArtifactCommandWorkStep::Complete(Emit::default())) };
            return Ok(ArtifactCommandWorkStep::Complete(BitmapEditor::paint_stroke(&stroke, &doc, &cfg, slot, interrupt)?));
        }
        let emit = BitmapEditor::dispatch(input.command, &doc, &cfg, view_state, selection)?;
        match input.command {
            BitmapEditorCommand::Solve | BitmapEditorCommand::CollapseSelected { .. } => Ok(ArtifactCommandWorkStep::Complete(address_the_fill_run(input, selection, emit)?)),
            BitmapEditorCommand::CommitFillSolve { pixels, decided, contradiction, width, height, source_revision, part, parts } => {
                let instance = u64::from(input.operation.app_instance_id);
                let Some((pixels, decided)) = crate::editor::bitmap::modes::edit::tools::fill::BitmapCommitJoin::take(instance, source_revision, *part, *parts, pixels, decided) else { return Ok(ArtifactCommandWorkStep::Complete(Emit::default())) };
                Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                    emit,
                    ephemeral: EphemeralEmit {
                        transient: vec![BitmapTransientMutation::SetSolve(SetSolve {
                            output_pixels: (!*contradiction && !pixels.is_empty()).then_some(pixels),
                            output_decided: (!*contradiction && !decided.is_empty()).then_some(decided),
                            contradiction: *contradiction,
                            output_width: *width,
                            output_height: *height,
                            source_revision: source_revision.clone(),
                        })],
                        ..Default::default()
                    },
                })
            }
            _ => Ok(ArtifactCommandWorkStep::Complete(emit)),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) { self.closing = true; }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        semio_framework_job::close_original_nested_step(cx, |cx, grant| {
            use semio_framework_job::InteractiveJobCloseStep;
            use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
            if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
            if let Some(owner) = self.remnant.as_mut() {
                let ran = cx.with_original_effect(grant, |_, effect| owner.step(4096, effect)).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
                let step = match ran {
                    Some((semio_framework_value::RetainedWorkPoll::Complete(turn), performed)) => { cx.consume_work(performed); semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: turn.result, work: 0 })? }
                    Some((semio_framework_value::RetainedWorkPoll::Pending { .. }, performed)) => { cx.consume_work(performed); RetainedCloneStep::Progress(Default::default()) }
                    None => RetainedCloneStep::Progress(Default::default()),
                };
                if owner.terminal_is_empty() { self.remnant = None; }
                return Ok(match step { RetainedCloneStep::Complete(progress) => InteractiveJobCloseStep::Complete { progress }, RetainedCloneStep::Progress(progress) => InteractiveJobCloseStep::Pending { progress } });
            }
            let Some(_) = self.pin.as_ref() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
            let bytes = size_of::<pin_solution::BitmapPinCursor>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            let cursor = self.pin.take().expect("pin workspace");
            match semio_framework_value::retirement::controlled::ControlledRetirement::new(cursor) {
                Ok(owner) => { self.remnant = Some(owner); cx.consume_fuel(1); Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }) }
                Err((error, cursor)) => { self.pin = Some(cursor); Err(semio_framework_job::OriginalTurnFailure::debit_original(error, cx)) }
            }
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.remnant.as_ref().map_or(Ok(if self.pin.is_some() { size_of::<pin_solution::BitmapPinCursor>() } else { 0 }), |owner| owner.next_copy_byte_demand()) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        if let Some(owner) = self.remnant.as_ref() { return owner.next_capacity_byte_demand(maximum_copy_bytes); }
        Ok(0)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.remnant.as_ref().map_or(Ok(0), |owner| owner.next_release_byte_demand()) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.remnant.as_ref().map_or(Ok(usize::from(self.pin.is_some())), |owner| owner.next_depth_demand()) }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn terminal_is_empty(&self) -> bool { self.pin.is_none() && self.remnant.is_none() }
}

/// 🏭️ The app-owned bounded tool-job factory. `qualified_tool_proof` refuses every typed command
/// that resolves to anything else, so this registration is what makes the whole roster reachable.
pub struct BitmapCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl BitmapCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: BITMAP_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }

    pub(super) fn register(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<BitmapEditor>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Self::new(&controller))
    }
}

impl semio_framework::ToolJobFactory for BitmapCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<BitmapEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<BitmapEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        BITMAP_RETAINED_COMMAND_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        bitmap_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: BITMAP_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for BitmapCommandJobFactory {
    type Owner = EditorApp<BitmapEditor>;
    const TOOL_IDS: &'static [&'static str] = BITMAP_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = WFC_BITMAP_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BITMAP_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

#[cfg(test)]
mod pin_retirement_tests {
    use super::*;
    use semio_framework_value_testing_allocator::observe_retirement_allocations;

    /// 🧾️ Actual cancelled pin jobs account for every heap event and release through the original caller.
    #[test]
    fn cancelled_pin_work_closes_actual_allocations_through_its_original_caller() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎮️commands/📌️pin-solution/🧪️tests/🧫️preview/🔣️.json")).unwrap();
        let mut grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
        grant.maximum_release_bytes = grant.maximum_capacity_bytes;
        for case in fixture["cursorCases"].as_array().unwrap() {
            let mut snapshot = BitmapSnapshot::reference_scene();
            snapshot.output.width = case["width"].as_u64().unwrap() as u32;
            snapshot.output.height = case["height"].as_u64().unwrap() as u32;
            snapshot.pinned.clear();
            let cells = pin_solution::pin_cells(&snapshot).unwrap();
            let pixels = crate::standards::v1::subsets::any::io::text::snapshot::encode_base64(&vec![0; cells]);
            for stop in 0..=2 {
                let mut work = BitmapCommandWork::new("keep-preview");
                work.pin = Some(pin_solution::BitmapPinCursor::new(cells));
                let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
                let mut allocated = 0;
                for _ in 0..stop {
                    caller.work_turn(grant, pin_solution::BITMAP_PIN_WORK_UNITS_PER_TURN as u64, |cx| {
                        let (turn, heap) = observe_retirement_allocations(|| work.pin.as_mut().unwrap().advance(&snapshot, &pixels, cx.retained_grant()));
                        let (output, progress) = turn?;
                        assert!(output.is_none());
                        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
                        assert!(progress.fits(grant));
                        allocated += heap.0;
                        cx.consume_retained(progress)?;
                        cx.consume_fuel(progress.copied_items.max(1) as u64);
                        Ok(())
                    }).unwrap();
                }
                assert_eq!(allocated, if stop == 0 { 0 } else { cells * size_of::<crate::schema::snapshot::BitmapPinnedPixel>() });
                caller.cancel().cancel_now();
                work.begin_close();
                let mut released = 0;
                let mut backing = 0;
                let mut close_turns = 0;
                for _ in 0..100000 {
                    if work.terminal_is_empty() { break; }
                    caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                        let (turn, heap) = observe_retirement_allocations(|| work.close_step(cx));
                        let step = turn?;
                        let progress = step.progress();
                        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
                        backing += heap.0;
                        released += heap.1;
                        close_turns += 1;
                        Ok(step)
                    })).unwrap();
                }
                assert!(work.terminal_is_empty());
                assert!(close_turns > 1);
                assert_eq!(released, allocated + backing, "{} cancellation frontier {stop}", case["id"]);
                assert!(snapshot.pinned.is_empty());
                caller.finish();
            }
        }
    }
    /// 📨️ The actual completion work emits no rows and preserves the complete newer cache for a stale source.
    #[test]
    fn stale_completion_cannot_overwrite_a_fresh_bitmap_cache() {
        use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
        let snapshot = BitmapSnapshot::reference_scene();
        let history = semio_plugin::HistoryView::empty();
        let config = NoConfig::default();
        let interaction = protocol::InteractionState::default();
        let hover = Default::default();
        let grant = semio_plugin::artifact_app_laws::fixture_retained_turn().grant;
        let cells = (snapshot.output.width * snapshot.output.height) as usize;
        let encode = crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;
        for case in fixture["cases"].as_array().unwrap() {
            let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
            let current: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
            let Some(revision) = current else { assert!(!pin_solution::completion_matches(&encode(&source), None)); continue; };
            let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "bitmap".into(), operation_id: 1, generation: 1, canonical_base_revision: revision, retained: grant, authoring_seed: "completion".into() };
            let command = BitmapEditorCommand::CommitFillSolve { pixels: encode(&vec![1;cells]), decided: encode(&vec![1;cells]), contradiction: false, width: snapshot.output.width, height: snapshot.output.height, source_revision: encode(&source), part: 0, parts: 0 };
            let input = ArtifactCommandInputs::<EditorApp<BitmapEditor>> { command: &command, snapshot: &snapshot, snapshot_owner: None, snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
            let mut cache = BitmapTransient { output_decided: None, output_pixels: Some(encode(&vec![0;cells])), contradiction: false, output_width: snapshot.output.width, output_height: snapshot.output.height, source_revision: encode(&revision) };
            let before = cache.clone();
            let mut work = BitmapCommandWork::new("commit-fill-solve");
            let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
            let step = caller.work_turn(grant, 1, |cx| { cx.consume_fuel(1); work.step(&input, cx) }).unwrap();
            let rows = match step { ArtifactCommandWorkStep::CompleteWithEphemeral { ephemeral, .. } => ephemeral.transient, ArtifactCommandWorkStep::Complete(_) => Vec::new(), _ => panic!("completion must settle") };
            let visible = case["visible"].as_bool().unwrap();
            assert_eq!(rows.len(), usize::from(visible), "{}", case["id"]);
            for row in rows { cache = vcs::apply_mutation(&cache, &row).unwrap().0; }
            assert_eq!(cache != before, visible, "{}", case["id"]);
            if !visible { assert_eq!(cache, before); }
            assert!(work.terminal_is_empty());
            caller.finish();
        }
    }

}

