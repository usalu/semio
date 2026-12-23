//! 🧵️ The retained selection stroke: restores the selection, computes the stroke coverage in bounded turns and publishes
//! ONE `fill-selection` leaf over it, cancellable before anything is published.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane, Emit};
use semio_s_artifact_raster_raster_editor_commands::commands::paint_stroke::{hex_color, paint_target_refusal, raster_fault};
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_editor_stroke::kernel::SelectionStrokePipeline;
use semio_s_artifact_raster_raster_editor_stroke::StrokeSettings;
use semio_s_artifact_raster_raster_import_ingress::image_storage::admit_mutations;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterSelectionSpans, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::fill_selection::{invariant, FillSelection};

const PREPARE: &[u8] = r#"{"en":"Reading the selection","de":"Auswahl wird gelesen"}"#.as_bytes();
const OUTLINE: &[u8] = r#"{"en":"Tracing the outline","de":"Umriss wird nachgezogen"}"#.as_bytes();
const TURN_UNITS: usize = 65_536;

/// ⏳️ The work of `strokeSelection`.
#[derive(Default)]
pub struct StrokeSelectionWork {
    pipeline: Option<Box<SelectionStrokePipeline>>,
}

fn color(config: &RasterConfig, settings: StrokeSettings) -> Result<Vec<f64>, &'static str> {
    if config.paint_target == "mask" {
        let grey = f64::from(config.mask_value.min(255)) / 255.0;
        return Ok(vec![grey, grey, grey, settings.alpha()]);
    }
    let mut channels = hex_color(&config.brush_color).ok_or("raster.brush.color-invalid")?;
    channels[3] = settings.alpha();
    Ok(channels)
}

fn published<A: RasterWorkApp>(input: &ArtifactCommandInputs<'_, A>, mutations: Vec<RasterMutation>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
    let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
    let notice = admit_mutations(input.snapshot, &mutations, locale)?;
    let mut emit: Emit<RasterMutation, RasterConfigMutation> = Emit { artifact_mutations: mutations, ..Default::default() };
    emit.effects.extend(notice.map(|message| semio_plugin::Effect::Notify { message }));
    Ok(ArtifactCommandWorkStep::Complete(emit))
}

impl<A: RasterWorkApp> ArtifactCommandWork<A> for StrokeSelectionWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        "strokeSelection"
    }

    fn extent(&self, command: &RasterCommand, _snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, RasterCommand::StrokeSelection(_)).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "raster stroke work is closing").into());
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "outline-grant", preview: b"" });
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        let RasterCommand::StrokeSelection(command) = input.command else { return Err(raster_fault("raster.internal.invariant").into()) };
        let config = input.config;
        let selection = config.pixel_selection.as_ref().filter(|selection| selection.layer_id == command.layer_id && selection.target == config.paint_target).ok_or_else(|| raster_fault("raster.selection.empty"))?;
        let settings = StrokeSettings::from_config(config).map_err(raster_fault)?;
        let Some(pipeline) = self.pipeline.as_mut() else {
            if let Some(refusal) = paint_target_refusal(&command.layer_id, input.snapshot, config) {
                return Err(refusal.into());
            }
            selection.validate()?;
            self.pipeline = Some(Box::new(SelectionStrokePipeline::new(selection.width, selection.height, settings.width, settings.position).map_err(raster_fault)?));
            return Ok(ArtifactCommandWorkStep::Progress { stage: "outline-prepare", preview: PREPARE });
        };
        let spans = &selection.spans;
        let progress = pipeline.advance(&|index| spans.get(index).copied(), TURN_UNITS, &mut || !cx.is_cancelled()).map_err(raster_fault)?;
        if !progress.done {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "outline-trace", preview: OUTLINE });
        }
        let rows = pipeline.take_rows();
        self.pipeline = None;
        if rows.is_empty() {
            return Err(raster_fault("raster.outline.nothing-to-stroke").into());
        }
        let coverage = RasterSelectionSpans::from_rows(rows.into_iter()).map_err(|_| raster_fault("raster.selection.reservation-failed"))?;
        let leaf = FillSelection { layer_id: command.layer_id.clone(), target: config.paint_target.clone(), color: color(config, settings).map_err(raster_fault)?, selection: Some(coverage) };
        invariant(&leaf).map_err(|_| raster_fault("raster.fill.invalid"))?;
        published(input, vec![RasterMutation::FillSelection(leaf)])
    }

    fn begin_close(&mut self) {
        self.pipeline = None;
    }
}

/// 📇️ The tool ids the selection stroke factory serves.
pub const RASTER_STROKE_TOOL_IDS: &[&str] = &["strokeSelection"];
/// 📦️ The wire bytes one stroke command may carry.
const RAW_BYTES: usize = 65_536;
/// 📦️ The bytes one stroke edit may publish: its coverage runs and records.
const OUTPUT_BYTES: usize = 16_777_216 * 4 * 4 + 65_536;
const PAYLOAD_SCHEMA: &str = "raster.tool-command.v1";

/// 📜️ The execution contract of the selection stroke.
pub fn raster_stroke_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(RAW_BYTES, 4096, 1024, OUTPUT_BYTES, 7500, 64, 1)
}

/// 🏭️ The job factory of the selection stroke for the raster app `A`.
pub struct RasterStrokeJobFactory<A: RasterWorkApp> {
    keys: Vec<ToolFactoryKey>,
    app: std::marker::PhantomData<fn() -> A>,
}

impl<A: RasterWorkApp> RasterStrokeJobFactory<A> {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: RASTER_STROKE_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller_id, *id)).collect(), app: std::marker::PhantomData }
    }
}

impl<A: RasterWorkApp> semio_framework::ToolJobFactory for RasterStrokeJobFactory<A> {
    type Payload = ArtifactRetainedCommandPayload<A>;
    type Job = ArtifactRetainedCommandJob<A>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        raster_stroke_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl<A: RasterWorkApp> ArtifactOwnedToolJobFactory for RasterStrokeJobFactory<A> {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = RASTER_STROKE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "strokeSelection", lanes: &[ArtifactToolPublicationLane::Artifact] }];
}
