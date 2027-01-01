//! 🧵️ `importDocument` over the paged natural-file route: a file of any size up to the bound arrives in chunks and replaces the drawing's
//! content in one edit; SVG is read a bounded step per call. The file itself reaches no command and no event.

use crate::image_stream::{declare, german, left_out, refusal, MEDIA_TYPE};
use semio_framework::{ActionArgDef, MediaError};
use semio_plugin::{DslValue, FileActionSpec, NaturalFileNotice, NaturalFileStream};
use semio_s_artifact_draw_drawing_model::limits::DrawingSize;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_id, DrawingArtboard};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::report::svg_import_notice;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::SvgImportJob;
use semio_s_artifact_draw_drawing_read::{drawing_from_file, ImportFormat};
use std::collections::BTreeSet;

/// 🪪️ The action that takes the file.
pub const ACTION: &str = "importDocument";
/// 📎️ The extensions taken.
pub const ACCEPT: &str = ".svg,.dxf,.dwg,.pdf,.txt,.json";
/// 📏️ The most bytes of one file.
pub const MAXIMUM_BYTES: u32 = 33_554_432;
/// 📎️ The declaration of the paged route.
pub const FILE_ACTION: FileActionSpec = FileActionSpec { action: ACTION, accept: ACCEPT, media_type: MEDIA_TYPE, maximum_bytes: MAXIMUM_BYTES };
/// ⛽️ SVG elements or picture runs one step takes.
const SVG_STEP: usize = 64;

/// 🎛️ The declaration `importDocument` carries in the manifest.
pub fn file_args() -> Vec<ActionArgDef> {
    declare(ACCEPT, MAXIMUM_BYTES)
}

enum Stage {
    Collect(Vec<u8>),
    Markup(Box<SvgImportJob>),
    Done,
}

/// 📄️ One file on its way to replace what the drawing held when the import began.
pub struct DocumentStream {
    stage: Stage,
    name: String,
    drawing: String,
    size: DrawingSize,
    roots: Vec<String>,
    assets: BTreeSet<String>,
    notice: Option<NaturalFileNotice>,
    german: bool,
}

impl DocumentStream {
    fn replace(&self, imported: DrawingSnapshot) -> Result<Vec<DrawingMutation>, MediaError> {
        self.size.admit(DrawingSize::of(&imported)).map_err(|_| refusal("drawing.import.size"))?;
        let mut mutations: Vec<DrawingMutation> = self.roots.iter().map(|id| DrawingMutation::DeleteLayer(semio_s_artifact_draw_drawing_structure::delete_layer::mutation::DeleteLayer { layer_id: id.clone().into() })).collect();
        for (id, asset) in (0..imported.assets.len()).filter_map(|at| imported.assets.entry_at(at)) {
            if !self.assets.contains(&id.to_string_owner()) {
                mutations.push(DrawingMutation::ImportImageAsset(semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset { asset_id: id.to_string_owner().into(), asset: asset.clone() }));
            }
        }
        for layer in (0..imported.layers.len()).filter_map(|at| imported.layers.get(at)) {
            mutations.push(DrawingMutation::CreateLayer(semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer { parent_id: None, index: None, layer: Box::new(layer.clone()) }));
        }
        let artboard = imported.artboard.as_ref().map(|artboard| DrawingArtboard { width: artboard.width, height: artboard.height });
        mutations.push(DrawingMutation::SetArtboard(semio_s_artifact_draw_drawing_mutations::artboard::SetArtboard { artboard }));
        Ok(mutations)
    }
}

impl NaturalFileStream<Vec<DrawingMutation>> for DocumentStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        let Stage::Collect(bytes) = &mut self.stage else { return Err(refusal("drawing.import.unreadable")) };
        bytes.try_reserve(chunk.len()).map_err(|_| refusal("drawing.picture.memory"))?;
        bytes.extend_from_slice(chunk);
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<Vec<DrawingMutation>>, MediaError> {
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Collect(bytes) => {
                let format = ImportFormat::of(&self.name, &bytes);
                if format != ImportFormat::Svg {
                    let imported = drawing_from_file(format, &bytes, &self.drawing).map_err(|_| refusal("drawing.import.unreadable"))?;
                    let notice = left_out(imported.losses.notice(&format.name().to_uppercase(), self.german));
                    let mutations = self.replace(imported.snapshot)?;
                    self.notice = notice;
                    return Ok(Some(mutations));
                }
                let source = std::str::from_utf8(&bytes).map_err(|_| refusal("drawing.import.encoding"))?;
                self.stage = Stage::Markup(Box::new(SvgImportJob::new(source, &self.drawing).map_err(|_| refusal("drawing.import.unreadable"))?));
                Ok(None)
            }
            Stage::Markup(mut job) => {
                if !job.step(SVG_STEP).map_err(|_| refusal("drawing.import.unreadable"))?.done {
                    self.stage = Stage::Markup(job);
                    return Ok(None);
                }
                let notice = left_out(svg_import_notice(job.dropped(), self.german));
                let imported = job.take().map_err(|_| refusal("drawing.import.unreadable"))?;
                let mutations = self.replace(imported)?;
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

/// 🫴️ The reader of the file of one `importDocument`.
pub fn stream(args: Option<&DslValue>, snapshot: &DrawingSnapshot) -> Result<Box<dyn NaturalFileStream<Vec<DrawingMutation>>>, MediaError> {
    let roots = (0..snapshot.layers.len()).filter_map(|at| snapshot.layers.get(at)).map(|layer| layer_id(layer).to_string_owner()).collect();
    let assets = (0..snapshot.assets.len()).filter_map(|at| snapshot.assets.entry_at(at)).map(|(key, _)| key.to_string_owner()).collect();
    let name = args.and_then(|args| args.get("fileName")).and_then(DslValue::as_str).unwrap_or_default().to_owned();
    Ok(Box::new(DocumentStream { stage: Stage::Collect(Vec::new()), name, drawing: snapshot.id.to_string_owner(), size: DrawingSize::of(snapshot), roots, assets, notice: None, german: german(args) }))
}
