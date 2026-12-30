//! 🧵️ The retained work of the six geometry commands, one bounded step at a time, cancellable before anything is
//! published, and the job factory that mounts it.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::Emit;
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_geometry::nudge_layer::{move_layer, moves_pixels, selected_owner};
use semio_s_artifact_raster_raster_editor_geometry::resize_image::ImageResize;
use semio_s_artifact_raster_raster_editor_geometry::transform_selection::SelectionTransform;
use semio_s_artifact_raster_raster_editor_geometry::{change_canvas_size, controls, crop_canvas, fault, transform_canvas, transform_layer};
use semio_s_artifact_raster_raster_editor_session::config::RasterConfigMutation;
use semio_s_artifact_raster_raster_editor_session::RASTER_INTERACTION_DOMAIN;
use semio_s_artifact_raster_raster_import_ingress::image_storage::admit_mutations;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

const PREPARE: &[u8] = r#"{"en":"Preparing the transform","de":"Transformation wird vorbereitet"}"#.as_bytes();
const RENDER: &[u8] = r#"{"en":"Transforming the selection","de":"Auswahl wird transformiert"}"#.as_bytes();

const RESIZE: &[u8] = r#"{"en":"Resizing the image","de":"Bildgröße wird geändert"}"#.as_bytes();

/// ⏳️ The work of the six geometry commands.
#[derive(Default)]
pub struct GeometryWork {
    tool: &'static str,
    job: Option<SelectionTransform>,
    resize: Option<Box<ImageResize>>,
}

impl GeometryWork {
    /// 🎟️ The work of `tool`, one of the raster geometry tool ids.
    pub fn new(tool: &'static str) -> Self {
        Self { tool, job: None, resize: None }
    }
}

fn published<A: RasterWorkApp>(input: &ArtifactCommandInputs<'_, A>, mutations: Vec<RasterMutation>, config_mutations: Vec<RasterConfigMutation>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
    let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("en", |view| view.locale.as_str());
    let notice = admit_mutations(input.snapshot, &mutations, locale)?;
    let mut emit: Emit<RasterMutation, RasterConfigMutation> = Emit { artifact_mutations: mutations, config_mutations, ..Default::default() };
    emit.effects.extend(notice.map(|message| semio_plugin::Effect::Notify { message }));
    Ok(ArtifactCommandWorkStep::Complete(emit))
}

impl<A: RasterWorkApp> ArtifactCommandWork<A> for GeometryWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool
    }

    fn extent(&self, command: &RasterCommand, _snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, RasterCommand::TransformLayer(_) | RasterCommand::TransformSelection(_) | RasterCommand::NudgeLayer(_) | RasterCommand::ResizeImage(_) | RasterCommand::ChangeCanvasSize(_) | RasterCommand::CropCanvas(_) | RasterCommand::TransformCanvas(_)).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "raster geometry work is closing").into());
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "geometry-grant", preview: b"" });
        }
        if let Some(resize) = self.resize.as_mut() {
            let done = resize.step(input.snapshot).map_err(fault)?;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            return match done {
                Some(mutations) => {
                    self.resize = None;
                    published(input, mutations, Vec::new())
                }
                None => Ok(ArtifactCommandWorkStep::Progress { stage: "geometry-resize", preview: RESIZE }),
            };
        }
        if self.job.is_none() {
            match input.command {
                RasterCommand::TransformLayer(command) => {
                    let change = transform_layer::change(command, input.snapshot).map_err(fault)?;
                    return published(input, change.map(RasterMutation::ChangeLayerTransform).into_iter().collect(), Vec::new());
                }
                RasterCommand::ChangeCanvasSize(command) => {
                    let change = change_canvas_size::change(command, input.snapshot.canvas).map_err(fault)?;
                    return published(input, change.map(RasterMutation::ChangeCanvas).into_iter().collect(), Vec::new());
                }
                RasterCommand::CropCanvas(command) => {
                    let change = crop_canvas::change(command, input.snapshot.canvas).map_err(fault)?;
                    return published(input, change.map(RasterMutation::ChangeCanvas).into_iter().collect(), Vec::new());
                }
                RasterCommand::TransformCanvas(command) => {
                    return published(input, transform_canvas::mutations(command, input.snapshot).map_err(fault)?, Vec::new());
                }
                RasterCommand::ResizeImage(command) => {
                    match ImageResize::from_command(command, input.snapshot).map_err(fault)? {
                        Some(resize) => self.resize = Some(Box::new(resize)),
                        None => return published(input, Vec::new(), Vec::new()),
                    }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                    cx.consume_fuel(1);
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "geometry-prepare", preview: PREPARE });
                }
                RasterCommand::TransformSelection(command) => match SelectionTransform::from_command(command).map_err(fault)? {
                    Some(job) => self.job = Some(job),
                    None => return published(input, Vec::new(), Vec::new()),
                },
                RasterCommand::NudgeLayer(command) => {
                    let layer = match input.interaction.selection.get(RASTER_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()) {
                        Some([layer]) => layer.to_string(),
                        _ => return Err(fault("raster.selection.one-layer-required").into()),
                    };
                    selected_owner(&command.layer_id, std::slice::from_ref(&layer)).map_err(fault)?;
                    if !moves_pixels(input.config, &layer) {
                        let change = move_layer(command, &layer, input.snapshot).map_err(fault)?;
                        return published(input, change.map(RasterMutation::ChangeLayerTransform).into_iter().collect(), Vec::new());
                    }
                    if !command.dx.is_finite() || !command.dy.is_finite() || command.dx.abs() > 1e6 || command.dy.abs() > 1e6 {
                        return Err(fault("raster.transform.invalid").into());
                    }
                    let matrix = [1.0, 0.0, 0.0, 1.0, command.dx, command.dy];
                    if controls::identity(matrix) {
                        return published(input, Vec::new(), Vec::new());
                    }
                    let filter = controls::filter("bilinear").map_err(fault)?;
                    self.job = Some(SelectionTransform::new(layer, input.config.paint_target.clone(), matrix, filter));
                }
                _ => return Err(fault("raster.internal.invariant").into()),
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(ArtifactCommandWorkStep::Progress { stage: "geometry-prepare", preview: PREPARE });
        }
        let job = self.job.as_mut().ok_or_else(|| fault("raster.internal.invariant"))?;
        let done = job.step(input.snapshot, input.config).map_err(fault)?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        match done {
            Some(edit) => {
                self.job = None;
                let (mutations, selection) = edit.into_parts();
                published(input, mutations, vec![selection])
            }
            None => Ok(ArtifactCommandWorkStep::Progress { stage: "geometry-sample", preview: RENDER }),
        }
    }

    fn begin_close(&mut self) {
        self.job = None;
        self.resize = None;
    }
}

/// 📇️ The tool ids the geometry factory serves.
pub const RASTER_GEOMETRY_TOOL_IDS: &[&str] = &["transformLayer", "transformSelection", "nudgeLayer", "resizeImage", "changeCanvasSize", "cropCanvas", "transformCanvas"];
/// 📦️ The wire bytes one geometry command may carry.
const RAW_BYTES: usize = 65_536;
/// 📦️ The bytes one geometry edit may publish: every image of the document once, and its records.
const OUTPUT_BYTES: usize = 16_777_216 * 4 * 4 + 4096 * (4096 * 6 + 512) + 64 * (4096 * 6 + 128) + 65_536;
const PAYLOAD_SCHEMA: &str = "raster.tool-command.v1";

/// 📜️ The execution contract of every geometry tool.
pub fn raster_geometry_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(RAW_BYTES, 4096, 1024, OUTPUT_BYTES, 7500, 64, 1)
}

/// 🏭️ The job factory of the geometry tools for the raster app `A`.
pub struct RasterGeometryJobFactory<A: RasterWorkApp> {
    keys: Vec<ToolFactoryKey>,
    app: std::marker::PhantomData<fn() -> A>,
}

impl<A: RasterWorkApp> RasterGeometryJobFactory<A> {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: RASTER_GEOMETRY_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller_id, *id)).collect(), app: std::marker::PhantomData }
    }
}

impl<A: RasterWorkApp> semio_framework::ToolJobFactory for RasterGeometryJobFactory<A> {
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
        raster_geometry_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl<A: RasterWorkApp> ArtifactOwnedToolJobFactory for RasterGeometryJobFactory<A> {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = RASTER_GEOMETRY_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "transformLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "transformSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "nudgeLayer", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "resizeImage", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "changeCanvasSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "cropCanvas", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "transformCanvas", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}
