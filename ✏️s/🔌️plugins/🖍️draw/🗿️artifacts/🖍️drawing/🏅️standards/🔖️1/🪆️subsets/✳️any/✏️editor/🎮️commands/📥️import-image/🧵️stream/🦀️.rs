//! 🧵️ `importImage` over the paged natural-file route: a picked, dropped or pasted PNG, JPEG or SVG file of any size up to the bound
//! arrives in chunks, is admitted one bounded step per call and becomes one edit. Several files come one after the other, each its own edit. The file itself reaches no command and no event.

use semio_framework::{ActionArgDef, ArgPresentation, MediaError};
use semio_plugin::{DslValue, FileActionSpec, NaturalFileNotice, NaturalFileStream, NATURAL_FILE_PORT};
use semio_s_artifact_draw_drawing_editor_commands::import_image::place::{layer_identity, place, resolve, ContentHasher, Destination, Placement};
use semio_s_artifact_draw_drawing_model::limits::DrawingSize;
use semio_s_artifact_draw_drawing_model::picture_pixels::{asset_name, AdmissionJob};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_id, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::report::svg_import_notice;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::SvgImportJob;
use std::collections::BTreeSet;

/// 🪪️ The action that takes the file.
pub const ACTION: &str = "importImage";
/// 📎️ The extensions taken.
pub const ACCEPT: &str = ".png,.jpg,.jpeg,.svg";
/// 🧷️ The media type of the source; the file's own type is told by its content.
pub const MEDIA_TYPE: &str = "application/octet-stream";
/// 📏️ The most bytes of one file.
pub const MAXIMUM_BYTES: u32 = 33_554_432;
/// 📎️ The declaration of the paged route.
pub const FILE_ACTION: FileActionSpec = FileActionSpec { action: ACTION, accept: ACCEPT, media_type: MEDIA_TYPE, maximum_bytes: MAXIMUM_BYTES };
/// ⛽️ SVG elements or picture runs one step takes.
const SVG_STEP: usize = 64;
/// 🪜️ How far a layer that would cover another one's corner is moved down and right.
const CASCADE: f64 = 16.0;
/// 📢️ The notice that says what was left out, its sentence written in the language the host names.
const LEFT_OUT: &str = "drawing.import.left-out";

/// 🎛️ The hidden arguments that declare the paged route of an action.
pub fn declare(accept: &str, maximum_bytes: u32) -> Vec<ActionArgDef> {
    let hidden = |id: &str, value: DslValue| {
        let mut argument = ActionArgDef::text(id, semio_ui_locale::LocalizedLabel::native(id, id));
        argument.presentation = Some(ArgPresentation::Hidden);
        argument.default = Some(value);
        argument
    };
    vec![hidden("fileAccept", DslValue::String(accept.into())), hidden("fileMediaType", DslValue::String(MEDIA_TYPE.into())), hidden("fileMaximumBytes", DslValue::uint(maximum_bytes as _)), hidden("fileName", DslValue::String(String::new())), hidden("language", DslValue::String(String::new()))]
}

/// 🎛️ The declaration `importImage` carries in the manifest.
pub fn file_args() -> Vec<ActionArgDef> {
    declare(ACCEPT, MAXIMUM_BYTES)
}

/// 🚫️ A refusal the shell words from the drawing's notices.
pub(crate) fn refusal(code: &str) -> MediaError {
    MediaError::Payload(NATURAL_FILE_PORT.to_string(), code.to_string())
}

/// 📛️ The file name without its ending.
pub(crate) fn stem(name: &str) -> &str {
    name.rsplit_once('.').map(|(stem, _)| stem).filter(|stem| !stem.is_empty()).unwrap_or(name)
}

/// 📣️ The one notice of what a file holds that the drawing does not.
pub(crate) fn left_out(sentence: String) -> Option<NaturalFileNotice> {
    (!sentence.is_empty()).then(|| NaturalFileNotice::new(LEFT_OUT, semio_framework::Severity::Warning).with("sentence", &sentence))
}

/// 🗣️ Whether the host asks for German sentences.
pub(crate) fn german(args: Option<&DslValue>) -> bool {
    args.and_then(|args| args.get("language")).and_then(DslValue::as_str).is_some_and(|language| language.starts_with("de"))
}

/// 🪪️ Every layer id of `nodes`, groups included.
fn ids<'a>(nodes: impl Iterator<Item = &'a DrawingLayerNode>, held: &mut BTreeSet<String>) {
    for node in nodes {
        held.insert(layer_id(node).to_string_owner());
        if let DrawingLayerNode::Group(group) = node {
            for child in (0..group.children.len()).filter_map(|at| group.children.get(at)) {
                ids(std::iter::once(child), held);
            }
        }
    }
}

enum Stage {
    Collect(Vec<u8>),
    Picture(Box<AdmissionJob>),
    Markup(Box<SvgImportJob>),
    Done,
}

/// 🖼️ One file on its way into the drawing as it was when the import began.
pub struct ImageStream {
    stage: Stage,
    hash: Option<ContentHasher>,
    destination: Destination,
    point: Option<[f64; 2]>,
    drawing: String,
    size: DrawingSize,
    assets: BTreeSet<String>,
    layers: BTreeSet<String>,
    name: String,
    corners: Vec<[f64; 2]>,
    notice: Option<NaturalFileNotice>,
    german: bool,
}

impl ImageStream {
    /// 🆔️ A layer id the drawing does not hold yet, derived from the content.
    fn fresh(&self, content: &str) -> String {
        (self.layers.len()..).map(|index| layer_identity(content.as_bytes(), index)).find(|id| !self.layers.contains(id)).unwrap_or_default()
    }

    fn admit(&self, after: DrawingSize) -> Result<(), MediaError> {
        self.size.admit(after).map_err(|_| refusal("drawing.import.size"))
    }

    /// 🪜️ The first place from `(left, top)` down the cascade where no layer of the drawing has its corner.
    fn free(&self, mut left: f64, mut top: f64) -> [f64; 2] {
        while self.corners.iter().any(|[x, y]| (x - left).abs() < 0.5 && (y - top).abs() < 0.5) {
            left += CASCADE;
            top += CASCADE;
        }
        [left, top]
    }

    fn open(&mut self, bytes: Vec<u8>) -> Result<Stage, MediaError> {
        if bytes.starts_with(b"\x89PNG") || bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            return AdmissionJob::new(bytes).map(|job| Stage::Picture(Box::new(job))).map_err(|fault| refusal(fault.code()));
        }
        let source = String::from_utf8(bytes).ok().filter(|text| text.contains("<svg") || text.contains(":svg")).ok_or_else(|| refusal("drawing.import.image-type"))?;
        if self.destination.replacement.is_some() {
            return Err(refusal("drawing.import.replace-target"));
        }
        let content = self.hash.take().ok_or_else(|| refusal("drawing.import.unreadable"))?.finish();
        SvgImportJob::rooted(&source, &self.drawing, &self.fresh(&content)).map(|job| Stage::Markup(Box::new(job))).map_err(|_| refusal("drawing.import.unreadable"))
    }
}

impl NaturalFileStream<Vec<DrawingMutation>> for ImageStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        let Stage::Collect(bytes) = &mut self.stage else { return Err(refusal("drawing.import.unreadable")) };
        bytes.try_reserve(chunk.len()).map_err(|_| refusal("drawing.picture.memory"))?;
        bytes.extend_from_slice(chunk);
        if bytes.starts_with(b"\x89PNG") || bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            self.hash = None;
        } else if let Some(hash) = self.hash.as_mut() {
            hash.update(chunk);
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<Vec<DrawingMutation>>, MediaError> {
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Collect(bytes) => {
                self.stage = self.open(bytes)?;
                Ok(None)
            }
            Stage::Picture(mut job) => {
                let Some(picture) = job.advance().map_err(|fault| refusal(fault.code()))? else {
                    self.stage = Stage::Picture(job);
                    return Ok(None);
                };
                let asset = asset_name(&picture);
                let size = [picture.width, picture.height];
                let added = (!self.assets.contains(&asset)).then_some(picture);
                if self.destination.replacement.is_none() {
                    self.admit(DrawingSize { layers: self.size.layers + 1, roots: self.size.roots + usize::from(self.destination.parent.is_none()), assets: self.size.assets + usize::from(added.is_some()), ..self.size })?;
                }
                let [width, height] = size.map(f64::from);
                let [left, top] = self.free(self.point.map_or(0.0, |[x, _]| x - width / 2.0), self.point.map_or(0.0, |[_, y]| y - height / 2.0));
                let placement = Placement { layer: self.fresh(&asset), name: stem(&self.name), asset, size, point: Some([left + width / 2.0, top + height / 2.0]), left: None, shift: 0 };
                Ok(Some(place(&self.destination, added, placement).mutations))
            }
            Stage::Markup(mut job) => {
                if !job.step(SVG_STEP).map_err(|_| refusal("drawing.import.unreadable"))?.done {
                    self.stage = Stage::Markup(job);
                    return Ok(None);
                }
                let notice = left_out(svg_import_notice(job.dropped(), self.german));
                let imported = job.take().map_err(|_| refusal("drawing.import.unreadable"))?;
                let [width, height] = imported.artboard.as_ref().map_or([0.0, 0.0], |artboard| [artboard.width, artboard.height]);
                let [left, top] = self.free(self.point.map_or(0.0, |[x, _]| x - width / 2.0), self.point.map_or(0.0, |[_, y]| y - height / 2.0));
                let added = DrawingSize::of(&imported);
                self.admit(DrawingSize { layers: self.size.layers + added.layers, roots: self.size.roots + added.roots, assets: self.size.assets + added.assets, ..self.size })?;
                let mut mutations = Vec::new();
                for (id, asset) in (0..imported.assets.len()).filter_map(|at| imported.assets.entry_at(at)) {
                    if !self.assets.contains(&id.to_string_owner()) {
                        mutations.push(DrawingMutation::ImportImageAsset(semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset { asset_id: id.to_string_owner().into(), asset: asset.clone() }));
                    }
                }
                for (at, layer) in (0..imported.layers.len()).filter_map(|at| imported.layers.get(at)).enumerate() {
                    let mut layer = layer.clone();
                    if let DrawingLayerNode::Group(group) = &mut layer {
                        group.base.transform.x += left;
                        group.base.transform.y += top;
                        if !self.name.is_empty() && !job.keeps_group_name() {
                            group.base.name = stem(&self.name).to_string().into();
                        }
                    }
                    mutations.push(DrawingMutation::CreateLayer(semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer { parent_id: self.destination.parent.clone().map(Into::into), index: self.destination.index.map(|index| index + at), layer: Box::new(layer) }));
                }
                self.notice = notice;
                Ok(Some(mutations))
            }
            Stage::Done => Err(refusal("drawing.import.unreadable")),
        }
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }
}

/// 🫴️ The reader of one file of `importImage`: `x`, `y`, `parentId`, `insertIndex`, `replaceId`, `fileName` and `language` are optional.
pub fn stream(args: Option<&DslValue>, snapshot: &DrawingSnapshot) -> Result<Box<dyn NaturalFileStream<Vec<DrawingMutation>>>, MediaError> {
    let get = |key: &str| args.and_then(|args| args.get(key));
    let text = |key: &str| get(key).and_then(DslValue::as_str).filter(|value| !value.is_empty()).map(str::to_string);
    let point = get("x").and_then(DslValue::as_f64).zip(get("y").and_then(DslValue::as_f64)).filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| [x, y]);
    let index = get("insertIndex").and_then(DslValue::as_u64).and_then(|index| usize::try_from(index).ok());
    let destination = resolve(snapshot, text("parentId"), index, text("replaceId").as_deref()).map_err(refusal)?;
    let assets = (0..snapshot.assets.len()).filter_map(|at| snapshot.assets.entry_at(at)).map(|(key, _)| key.to_string_owner()).collect();
    let mut layers = BTreeSet::new();
    ids((0..snapshot.layers.len()).filter_map(|at| snapshot.layers.get(at)), &mut layers);
    let corners = (0..snapshot.layers.len()).filter_map(|at| snapshot.layers.get(at)).map(|layer| [layer_base(layer).transform.x, layer_base(layer).transform.y]).collect();
    let name = text("fileName").unwrap_or_default();
    Ok(Box::new(ImageStream { stage: Stage::Collect(Vec::new()), hash: Some(ContentHasher::default()), destination, point, drawing: snapshot.id.to_string_owner(), size: DrawingSize::of(snapshot), assets, layers, name, corners, notice: None, german: german(args) }))
}
