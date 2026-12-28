//! 🧵️ The retained text and shape work: renders the content in bounded turns, hashes the image in byte grants and publishes
//! the layer and its asset at once, cancellable before anything is published.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_raster_raster_content::RasterLayerContent;
use semio_s_artifact_raster_raster_content_render::{RasterContentImage, RasterContentPhase, RasterContentRenderJob};
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_content::add_text_layer::AddTextLayer;
use semio_s_artifact_raster_raster_editor_content::edit_layer_content::EditLayerContent;
use semio_s_artifact_raster_raster_editor_content::{edited_content, new_placement, replaced_placement, shape_content, text_commit, text_content, ContentExtent, PlannedContent, TextCommit};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfigMutation, RasterPaintTools};
use semio_s_artifact_raster_raster_editor_session::layer_selection::select_layer_effect;
use semio_s_artifact_raster_raster_editor_stroke::StrokeSettings;
use semio_s_artifact_raster_raster_import_ingress::image_storage::admit_mutations;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{create_raster_id, find_layer, layer_node_id, raster_image_key, require_layer_edit, semio_image_from_rgba8, RasterBlendMode, RasterImageContentHash, RasterImagePayload, RasterLayerNode, RasterPixelContent, RasterTransform};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_layers::create_layer;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use std::sync::Arc;

const RENDER_TURNS: usize = 16;
const HASH_BYTES: usize = 32_768;

const PREPARE: &[u8] = r#"{"en":"Loading fonts","de":"Schriften werden geladen"}"#.as_bytes();
const LAYOUT: &[u8] = r#"{"en":"Laying out text","de":"Text wird gesetzt"}"#.as_bytes();
const DRAW: &[u8] = r#"{"en":"Drawing text or shape","de":"Text oder Form wird gezeichnet"}"#.as_bytes();
const FILE: &[u8] = r#"{"en":"Saving the layer image","de":"Ebenenbild wird gespeichert"}"#.as_bytes();

fn fault(code: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code)
}

/// 🎯️ What the rendered image becomes.
enum Target {
    New { anchor: [f64; 2], name: &'static str },
    Edit { layer_id: String, before: Option<ContentExtent> },
}

struct Filing {
    image: Arc<SemioImageSnapshot>,
    extent: ContentExtent,
    hash: RasterImageContentHash,
}

enum Stage {
    Measure(Box<RasterContentRenderJob>),
    Render(Box<RasterContentRenderJob>),
    File(Box<Filing>),
}

/// ⏳️ The work of the text and shape layer commands.
#[derive(Default)]
pub struct LayerContentWork {
    tool: &'static str,
    target: Option<Target>,
    content: Option<RasterLayerContent>,
    stage: Option<Stage>,
}

impl LayerContentWork {
    /// 🎟️ The work of `tool`, one of the text and shape tool ids.
    pub fn new(tool: &'static str) -> Self {
        Self { tool, ..Default::default() }
    }

    fn render(content: &RasterLayerContent) -> Result<Box<RasterContentRenderJob>, Fault> {
        RasterContentRenderJob::new(content).map(Box::new).map_err(|refusal| fault(refusal.code()))
    }
}

fn locale<A: RasterWorkApp>(input: &ArtifactCommandInputs<'_, A>) -> &'static str {
    match input.context.and_then(|context| context.view_state.as_deref()).map(|view| view.locale.as_str()) {
        Some(locale) if locale.starts_with("de") => "de",
        _ => "en",
    }
}

fn published<A: RasterWorkApp>(input: &ArtifactCommandInputs<'_, A>, mutations: Vec<RasterMutation>, selected: Option<&str>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
    let notice = admit_mutations(input.snapshot, &mutations, locale(input))?;
    let mut emit: Emit<RasterMutation, RasterConfigMutation> = Emit { artifact_mutations: mutations, ..Default::default() };
    if matches!(input.command, RasterCommand::CommitTextEdit(_)) && !input.config.paint_tools.text_edit.is_empty() {
        emit.config_mutations.push(RasterConfigMutation::SetPaintTools(RasterPaintTools { text_edit: String::new(), ..input.config.paint_tools.clone() }));
    }
    if let Some(id) = selected {
        emit.effects.push(select_layer_effect(id)?);
    }
    emit.effects.extend(notice.map(|message| semio_plugin::Effect::Notify { message }));
    Ok(ArtifactCommandWorkStep::Complete(emit))
}

type ContentLayer<'a> = (&'a RasterLayerContent, Option<String>, [u32; 2], &'a RasterTransform);

fn content_layer<'a>(snapshot: &'a RasterSnapshot, layer_id: &str) -> Result<ContentLayer<'a>, Fault> {
    require_layer_edit(&snapshot.layers, layer_id, false).map_err(Fault::from)?;
    match find_layer(&snapshot.layers, layer_id) {
        Some(RasterLayerNode::Pixel { content: Some(content), image_key, width: Some(width), height: Some(height), transform, .. }) => Ok((content, image_key.clone(), [*width, *height], transform)),
        _ => Err(fault("raster.content.not-editable")),
    }
}

/// 🔎️ Whether any layer or mask other than `layer_id`'s image still shows `key`.
fn referenced(layers: &[RasterLayerNode], key: &str, layer_id: &str) -> bool {
    layers.iter().any(|layer| match layer {
        RasterLayerNode::Pixel { image_key, mask, .. } => (layer_node_id(layer) != layer_id && image_key.as_deref() == Some(key)) || mask.as_ref().is_some_and(|mask| mask.image_key.as_deref() == Some(key)),
        RasterLayerNode::Group { children, mask, .. } => mask.as_ref().is_some_and(|mask| mask.image_key.as_deref() == Some(key)) || referenced(children, key, layer_id),
        RasterLayerNode::Adjustment { .. } => false,
    })
}

fn extent(rendered: &RasterContentImage) -> ContentExtent {
    ContentExtent { offset: [f64::from(rendered.offset_x), f64::from(rendered.offset_y)], size: [f64::from(rendered.image.width), f64::from(rendered.image.height)] }
}

impl LayerContentWork {
    fn admit<A: RasterWorkApp>(&mut self, input: &ArtifactCommandInputs<'_, A>) -> Result<Option<ArtifactCommandWorkStep<A>>, semio_framework_job::OriginalTurnFailure> {
        match input.command {
            RasterCommand::AddTextLayer(command) => self.add_text(input, command),
            RasterCommand::AddShapeLayer(command) => {
                let planned = shape_content(command, &input.config.brush_color, input.config.paint_tools.shape_sides).map_err(fault)?;
                self.add(planned, if locale(input) == "de" { "Form" } else { "Shape" })
            }
            RasterCommand::EditLayerContent(command) => self.edit(input, command),
            RasterCommand::CommitTextEdit(command) => match text_commit(command).map_err(fault)? {
                TextCommit::Add(command) => self.add_text(input, &command),
                TextCommit::Edit(command) => self.edit(input, &command),
                TextCommit::Nothing => published(input, Vec::new(), None).map(Some),
            },
            RasterCommand::RasterizeLayer(command) => {
                let (_, image_key, [width, height], _) = content_layer(input.snapshot, &command.layer_id)?;
                let change = ChangeLayerContent { layer_id: command.layer_id.clone(), expected_image_key: image_key.clone(), content: None, pixels: RasterPixelContent { image_key, width: Some(width), height: Some(height) }, transform: None };
                published(input, vec![RasterMutation::ChangeLayerContent(change)], None).map(Some)
            }
            RasterCommand::StrokeShape(command) => {
                let settings = StrokeSettings::from_config(input.config).map_err(fault)?;
                let planned = command.planned(settings, &input.config.brush_color).map_err(fault)?;
                self.edit(input, &planned)
            }
            _ => Err(fault("raster.internal.invariant").into()),
        }
    }

    fn add<A: RasterWorkApp>(&mut self, planned: PlannedContent, name: &'static str) -> Result<Option<ArtifactCommandWorkStep<A>>, semio_framework_job::OriginalTurnFailure> {
        self.stage = Some(Stage::Render(Self::render(&planned.content)?));
        self.target = Some(Target::New { anchor: planned.anchor, name });
        self.content = Some(planned.content);
        Ok(None)
    }

    fn add_text<A: RasterWorkApp>(&mut self, input: &ArtifactCommandInputs<'_, A>, command: &AddTextLayer) -> Result<Option<ArtifactCommandWorkStep<A>>, semio_framework_job::OriginalTurnFailure> {
        let planned = text_content(command, &input.config.brush_color).map_err(fault)?;
        self.add(planned, "Text")
    }

    fn edit<A: RasterWorkApp>(&mut self, input: &ArtifactCommandInputs<'_, A>, command: &EditLayerContent) -> Result<Option<ArtifactCommandWorkStep<A>>, semio_framework_job::OriginalTurnFailure> {
        let (current, ..) = content_layer(input.snapshot, &command.layer_id)?;
        let next = edited_content(command, current).map_err(fault)?;
        if next == *current {
            return published(input, Vec::new(), None).map(Some);
        }
        self.stage = Some(Stage::Measure(Self::render(current)?));
        self.target = Some(Target::Edit { layer_id: command.layer_id.clone(), before: None });
        self.content = Some(next);
        Ok(None)
    }

    fn file<A: RasterWorkApp>(&mut self, input: &ArtifactCommandInputs<'_, A>, filing: Filing) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        let Filing { image, extent, hash } = filing;
        let key = raster_image_key(hash.finish().ok_or_else(|| fault("raster.internal.invariant"))?);
        let size = [image.width, image.height];
        let mut mutations = Vec::new();
        if !input.snapshot.assets.contains_key(&key) {
            let asset = <RasterImagePayload as semio_framework_value_native_owned::owned::NativeReceiveMap<Arc<SemioImageSnapshot>>>::from_native(image);
            mutations.push(RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: key.clone(), asset }));
        }
        let content = self.content.take().ok_or_else(|| fault("raster.internal.invariant"))?;
        match self.target.take().ok_or_else(|| fault("raster.internal.invariant"))? {
            Target::New { anchor, name } => {
                let layer = RasterLayerNode::Pixel { id: create_raster_id("layer"), name: name.into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: RasterBlendMode::Normal, transform: new_placement(anchor, extent), mask: None, width: Some(size[0]), height: Some(size[1]), image_key: Some(key), content: Some(content), style: None };
                let id = layer_node_id(&layer).to_owned();
                mutations.push(RasterMutation::CreateLayer(create_layer::mutation::CreateLayer { parent_id: None, index: input.snapshot.layers.len(), layer: Box::new(layer) }));
                published(input, mutations, Some(&id))
            }
            Target::Edit { layer_id, before } => {
                let (_, previous, stated, transform) = content_layer(input.snapshot, &layer_id)?;
                let (transform, [width, height]) = replaced_placement(transform, stated, before.ok_or_else(|| fault("raster.internal.invariant"))?, extent);
                let dropped = previous.clone().filter(|old| *old != key && !referenced(&input.snapshot.layers, old, &layer_id));
                mutations.push(RasterMutation::ChangeLayerContent(ChangeLayerContent { layer_id, expected_image_key: previous, content: Some(content), pixels: RasterPixelContent { image_key: Some(key), width: Some(width), height: Some(height) }, transform: Some(transform) }));
                mutations.extend(dropped.map(|asset_id| RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id })));
                published(input, mutations, None)
            }
        }
    }

    fn advance<A: RasterWorkApp>(&mut self, input: &ArtifactCommandInputs<'_, A>, stage: Stage) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        match stage {
            Stage::Measure(mut job) => {
                if !job.advance(RENDER_TURNS).map_err(|refusal| fault(refusal.code()))?.done {
                    self.stage = Some(Stage::Measure(job));
                } else {
                    let measured = extent(&job.take_result().map_err(|refusal| fault(refusal.code()))?);
                    if let Some(Target::Edit { before, .. }) = self.target.as_mut() {
                        *before = Some(measured);
                    }
                    let content = self.content.as_ref().ok_or_else(|| fault("raster.internal.invariant"))?;
                    self.stage = Some(Stage::Render(Self::render(content)?));
                }
                Ok(ArtifactCommandWorkStep::Progress { stage: "content-measure", preview: PREPARE })
            }
            Stage::Render(mut job) => {
                let progress = job.advance(RENDER_TURNS).map_err(|refusal| fault(refusal.code()))?;
                if !progress.done {
                    self.stage = Some(Stage::Render(job));
                    let preview = match progress.phase {
                        RasterContentPhase::Fonts => PREPARE,
                        RasterContentPhase::Layout => LAYOUT,
                        _ => DRAW,
                    };
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "content-render", preview });
                }
                let rendered = job.take_result().map_err(|refusal| fault(refusal.code()))?;
                let extent = extent(&rendered);
                let image = Arc::new(semio_image_from_rgba8(rendered.image.width, rendered.image.height, rendered.image.pixels));
                self.stage = Some(Stage::File(Box::new(Filing { image, extent, hash: RasterImageContentHash::new() })));
                Ok(ArtifactCommandWorkStep::Progress { stage: "content-file", preview: FILE })
            }
            Stage::File(mut filing) => {
                if !filing.hash.advance(&filing.image, HASH_BYTES).map_err(fault)?.done {
                    self.stage = Some(Stage::File(filing));
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "content-file", preview: FILE });
                }
                self.file(input, *filing)
            }
        }
    }
}

impl<A: RasterWorkApp> ArtifactCommandWork<A> for LayerContentWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool
    }

    fn extent(&self, command: &RasterCommand, _snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, RasterCommand::AddTextLayer(_) | RasterCommand::AddShapeLayer(_) | RasterCommand::EditLayerContent(_) | RasterCommand::RasterizeLayer(_) | RasterCommand::CommitTextEdit(_) | RasterCommand::StrokeShape(_)).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, semio_framework_job::OriginalTurnFailure> {
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "raster content work is closing").into());
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "content-grant", preview: b"" });
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        match self.stage.take() {
            Some(stage) => self.advance(input, stage),
            None => Ok(match self.admit(input)? {
                Some(complete) => complete,
                None => ArtifactCommandWorkStep::Progress { stage: "content-prepare", preview: PREPARE },
            }),
        }
    }

    fn begin_close(&mut self) {
        self.stage = None;
        self.content = None;
        self.target = None;
    }
}
