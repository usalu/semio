//! 🔀️ Presentation files in and out: the figure-tile deck projected onto the shared slide-deck model (an overview slide of
//! the source picture, then one slide per tile whose box is the tile's crop) and back, and the per-slide PNG pictures.
//! The pptx, pdf and md codecs are the stdio deck exchange; json and txt are the native carriers. Whatever a format cannot
//! hold is returned as a [`Notice`].

use crate::PresentationSnapshot;
use semio_s_artifact_animate_presentation_inferences::{presentation_working_scene, FigureTileDraft, FigureTileFrame, FigureTileSource};
use semio_s_artifact_stdio_exchange_deck::{export_deck, import_deck, DeckFormat, DocBlock, DocRun, Language, Loss, SemioPoint2, SemioPresentationSnapshot, Slide, SlideFrame, SlidePictureImage, SlideShape};

//#region 🔖️Kinds
/// 📏️ The slide canvas in EMU: the 16:9 default of PowerPoint.
pub const SLIDE_WIDTH: f64 = 12_192_000.0;
pub const SLIDE_HEIGHT: f64 = 6_858_000.0;
/// 🗣️ The overview line standing for a source picture that travels as bytes and not as a link.
const EMBEDDED_SOURCE: &str = "embedded picture";
const SOURCE_KINDS: [&str; 4] = ["figure", "image", "video", "pdf"];
const GRID_COLUMNS: usize = 4;

/// 🗂️ The file formats a presentation is written to and read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Json,
    Md,
    Pdf,
    Png,
    Pptx,
    Txt,
}

impl FileKind {
    pub const EXPORTS: [FileKind; 6] = [FileKind::Json, FileKind::Md, FileKind::Pdf, FileKind::Png, FileKind::Pptx, FileKind::Txt];
    pub const IMPORTS: [FileKind; 5] = [FileKind::Json, FileKind::Md, FileKind::Pdf, FileKind::Pptx, FileKind::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            FileKind::Json => "json",
            FileKind::Md => "md",
            FileKind::Pdf => "pdf",
            FileKind::Png => "png",
            FileKind::Pptx => "pptx",
            FileKind::Txt => "txt",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            FileKind::Json => "application/json",
            FileKind::Md => "text/markdown",
            FileKind::Pdf => "application/pdf",
            FileKind::Png => "image/png",
            FileKind::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            FileKind::Txt => "text/plain",
        }
    }

    pub fn from_extension(extension: &str) -> Option<FileKind> {
        Self::EXPORTS.into_iter().find(|kind| kind.extension().eq_ignore_ascii_case(extension))
    }
}

/// ⚠️ One thing a conversion could not keep, in both editor languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub code: String,
    pub en: String,
    pub de: String,
}

impl Notice {
    fn new(code: &str, en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { code: code.into(), en: en.into(), de: de.into() }
    }

    pub fn message(&self, german: bool) -> &str {
        if german { &self.de } else { &self.en }
    }
}

impl From<&Loss> for Notice {
    fn from(loss: &Loss) -> Self {
        Self::new(loss.code(), loss.message(Language::En), loss.message(Language::De))
    }
}

fn link_only_notice() -> Notice {
    Notice::new("animate.presentation.picture-not-embedded", "The source picture is only linked, so the file holds its address and no picture.", "Das Quellbild ist nur verlinkt: Die Datei enthält seine Adresse, aber kein Bild.")
}

fn crops_notice() -> Notice {
    Notice::new("animate.presentation.crops-not-kept", "This format has no positions on a slide, so the crops of the tiles are not kept.", "Dieses Format kennt keine Positionen auf einer Folie: Die Zuschnitte der Kacheln gehen verloren.")
}

fn layout_notice(slides: usize) -> Notice {
    Notice::new("animate.presentation.slides-placed-on-grid", format!("{slides} slides carry no crop of the source picture: their tiles are placed on a grid and only their titles are kept."), format!("{slides} Folien enthalten keinen Zuschnitt des Quellbilds: Ihre Kacheln werden in einem Raster angeordnet, nur die Titel bleiben erhalten."))
}
//#endregion 🔖️Kinds

/// 🩺️ The notices as warnings of an io hop.
pub fn warnings(notices: &[Notice]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity, TextSpan};
    notices
        .iter()
        .map(|notice| {
            let mut diagnostic = Diagnostic::error("animate.presentation.notice", TextSpan::at(1, 1), notice.en.clone());
            diagnostic.code = FaultCode::new(notice.code.clone());
            diagnostic.severity = Severity::Warning;
            diagnostic
        })
        .collect()
}

//#region 🔖️Deck
fn slide_frame(frame: &FigureTileFrame) -> SlideFrame {
    SlideFrame { origin: SemioPoint2 { x: (frame.x * SLIDE_WIDTH).round(), y: (frame.y * SLIDE_HEIGHT).round() }, width: (frame.width * SLIDE_WIDTH).round(), height: (frame.height * SLIDE_HEIGHT).round() }
}

fn figure_frame(frame: &SlideFrame) -> Option<FigureTileFrame> {
    let micro = |value: f64| (value * 1_000_000.0).round() / 1_000_000.0;
    let figure = FigureTileFrame { x: micro(frame.origin.x / SLIDE_WIDTH), y: micro(frame.origin.y / SLIDE_HEIGHT), width: micro(frame.width / SLIDE_WIDTH), height: micro(frame.height / SLIDE_HEIGHT) };
    (figure.width > 0.0 && figure.height > 0.0 && figure.x >= 0.0 && figure.y >= 0.0 && figure.x + figure.width <= 1.000_001 && figure.y + figure.height <= 1.000_001).then_some(figure)
}

/// 🧵️ The text of a block, its runs joined.
fn block_text(block: &DocBlock) -> String {
    match block {
        DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs.iter().map(|run| run.text.as_str()).collect(),
        DocBlock::Code { text, .. } => text.clone(),
        DocBlock::Quote { blocks } => blocks.iter().map(block_text).collect::<Vec<_>>().join("\n"),
        DocBlock::List { items, .. } => items.iter().flat_map(|item| item.blocks.iter().map(block_text)).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

/// 🖼️ The bytes and media type of a `data:<mime>;base64,` picture link.
pub fn data_url_picture(src: &str) -> Option<(String, Vec<u8>)> {
    let (header, body) = src.strip_prefix("data:")?.split_once(',')?;
    let mime = header.strip_suffix(";base64")?;
    let bytes = base64_codec::base64_standard_decode(body.trim().as_bytes()).ok()?;
    mime.starts_with("image/").then(|| (mime.to_string(), bytes))
}

/// 📽️ The slide deck of a presentation: the overview of the source picture first, then one slide per tile.
pub fn slide_deck(snapshot: &PresentationSnapshot) -> (SemioPresentationSnapshot, Vec<Notice>) {
    let (source, tiles) = presentation_working_scene(snapshot);
    let picture = data_url_picture(&source.src);
    let mut notices = Vec::new();
    let link = if picture.is_some() { EMBEDDED_SOURCE.to_string() } else { source.src.clone() };
    let frame = slide_frame(&source.frame);
    let mut overview = vec![SlideShape::TextBox { frame, blocks: vec![DocBlock::paragraph(&link), DocBlock::paragraph(&source.kind)] }];
    match picture {
        Some((mime, bytes)) => overview.push(SlideShape::Picture { frame, image: SlidePictureImage { asset_id: "source".into(), mime, bytes } }),
        None if !source.src.is_empty() => notices.push(link_only_notice()),
        None => {}
    }
    let mut slides = vec![Slide { id: "overview".into(), layout_id: None, shapes: overview, notes: Vec::new() }];
    slides.extend(tiles.iter().map(|tile| Slide { id: tile.id.clone(), layout_id: None, shapes: vec![SlideShape::TextBox { frame: slide_frame(&tile.crop), blocks: vec![DocBlock::Heading { level: 1, style_id: None, runs: vec![DocRun::plain(&tile.name)] }] }], notes: Vec::new() }));
    (SemioPresentationSnapshot { slides, ..SemioPresentationSnapshot::default() }, notices)
}

/// 🖼️ The source figure the overview slide states, if `slide` is one.
fn overview_source(slide: &Slide) -> Option<FigureTileSource> {
    let (frame, blocks) = slide.shapes.iter().find_map(|shape| match shape {
        SlideShape::TextBox { frame, blocks } => Some((frame, blocks)),
        _ => None,
    })?;
    let [link, kind] = blocks.as_slice() else { return None };
    let kind = block_text(kind);
    if !SOURCE_KINDS.contains(&kind.as_str()) {
        return None;
    }
    let mut src = block_text(link);
    if src == EMBEDDED_SOURCE {
        src = slide.shapes.iter().find_map(|shape| match shape {
            SlideShape::Picture { image, .. } if !image.bytes.is_empty() => Some(format!("data:{};base64,{}", image.mime, base64_codec::base64_standard_encode(&image.bytes))),
            _ => None,
        })?;
    }
    let frame = figure_frame(frame).unwrap_or(FigureTileFrame { x: 0.0, y: 0.0, width: 1.0, height: 1.0 });
    Some(FigureTileSource { src, kind, frame, source_aspect: None, pdf_page: None })
}

fn grid_crop(index: usize) -> FigureTileFrame {
    let cell = 1.0 / GRID_COLUMNS as f64;
    FigureTileFrame { x: (index % GRID_COLUMNS) as f64 * cell, y: ((index / GRID_COLUMNS) as f64 * cell).min(1.0 - cell), width: cell, height: cell }
}

/// 📥️ What an opened file holds for the deck; `source` is `None` when the file states no source picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub source: Option<FigureTileSource>,
    pub tiles: Vec<FigureTileDraft>,
    pub notices: Vec<Notice>,
}

/// 📽️ The tiles of a slide deck. When the format keeps positions (`positioned`), a slide of one titled box is a tile cropped to
/// that box; any other slide is a tile on a grid named by its first line.
pub fn tiles_of_deck(deck: &SemioPresentationSnapshot, positioned: bool) -> Imported {
    let source = deck.slides.first().and_then(overview_source);
    let skipped = usize::from(source.is_some());
    let mut gridded = 0;
    let tiles = deck
        .slides
        .iter()
        .skip(skipped)
        .enumerate()
        .map(|(index, slide)| {
            let own = match slide.shapes.as_slice() {
                [SlideShape::TextBox { frame, blocks }] if positioned && blocks.len() == 1 && slide.notes.is_empty() => figure_frame(frame).map(|crop| (block_text(&blocks[0]), crop)),
                _ => None,
            };
            let (name, crop) = own.unwrap_or_else(|| {
                gridded += 1;
                let title = slide.shapes.iter().find_map(|shape| match shape {
                    SlideShape::TextBox { blocks, .. } => blocks.iter().map(block_text).find(|text| !text.trim().is_empty()),
                    _ => None,
                });
                (title.unwrap_or_else(|| format!("Slide {}", index + 1)), grid_crop(index))
            });
            FigureTileDraft { id: format!("tile-{}", index + 1), name, crop }
        })
        .collect();
    let notices = if positioned && gridded > 0 { vec![layout_notice(gridded)] } else { Vec::new() };
    Imported { source, tiles, notices }
}
//#endregion 🔖️Deck

//#region 🔖️Pictures
/// 🖼️ One exported file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    pub files: Vec<ExportedFile>,
    pub notices: Vec<Notice>,
}

fn file_name(stem: &str, kind: FileKind) -> String {
    let slug: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let slug = slug.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-");
    format!("{}.{}", if slug.is_empty() { "presentation" } else { slug.as_str() }, kind.extension())
}

fn source_stem(source: &FigureTileSource) -> &str {
    if source.src.starts_with("data:") {
        return "";
    }
    let name = source.src.rsplit('/').next().unwrap_or_default();
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// 🖼️ One PNG per slide cut out of `picture`, the PNG bytes of the source: the whole picture, then each tile's crop.
pub fn slide_pictures(snapshot: &PresentationSnapshot, picture: &[u8]) -> Result<Exported, String> {
    let (source, tiles) = presentation_working_scene(snapshot);
    let image = semio_framework_pixels::decode_png(picture).map_err(|error| format!("the source picture is not a readable PNG: {error}"))?;
    let frame = &source.frame;
    let pixels = |value: f64, origin: f64, extent: f64, size: u32| if extent > 0.0 { (((value - origin) / extent).clamp(0.0, 1.0) * f64::from(size)).round() as u32 } else { 0 };
    let cut = |crop: &FigureTileFrame| -> Option<(u32, u32, Vec<u8>)> {
        let (left, right) = (pixels(crop.x, frame.x, frame.width, image.width), pixels(crop.x + crop.width, frame.x, frame.width, image.width));
        let (top, bottom) = (pixels(crop.y, frame.y, frame.height, image.height), pixels(crop.y + crop.height, frame.y, frame.height, image.height));
        (right > left && bottom > top).then(|| {
            let row = |y: u32| &image.pixels[(y * image.width + left) as usize * 4..(y * image.width + right) as usize * 4];
            (right - left, bottom - top, (top..bottom).flat_map(row).copied().collect())
        })
    };
    let stem = source_stem(&source);
    let mut files = vec![ExportedFile { name: file_name(&format!("01 {stem} overview"), FileKind::Png), media_type: FileKind::Png.media_type(), bytes: picture.to_vec() }];
    let mut outside = 0;
    for (index, tile) in tiles.iter().enumerate() {
        let Some((width, height, rgba)) = cut(&tile.crop) else {
            outside += 1;
            continue;
        };
        let bytes = semio_framework_pixels::encode_png_rgba8(width, height, &rgba).map_err(|error| error.to_string())?;
        files.push(ExportedFile { name: file_name(&format!("{:02} {}", index + 2, tile.name), FileKind::Png), media_type: FileKind::Png.media_type(), bytes });
    }
    let notices = if outside > 0 { vec![Notice::new("animate.presentation.crop-outside-picture", format!("{outside} tiles lie outside the source picture and have no picture."), format!("{outside} Kacheln liegen außerhalb des Quellbilds und haben kein Bild."))] } else { Vec::new() };
    Ok(Exported { files, notices })
}
//#endregion 🔖️Pictures

//#region 🔖️Files
fn deck_format(kind: FileKind) -> Option<DeckFormat> {
    match kind {
        FileKind::Pptx => Some(DeckFormat::Pptx),
        FileKind::Pdf => Some(DeckFormat::Pdf),
        FileKind::Md => Some(DeckFormat::Md),
        _ => None,
    }
}

/// 🎬️ The presentation an imported file describes, on the default source figure when the file states none.
pub fn presentation_of(imported: Imported) -> PresentationSnapshot {
    let source = imported.source.unwrap_or_else(semio_s_artifact_animate_presentation_inferences::default_figure_tile_source);
    semio_s_artifact_animate_presentation_inferences::presentation_snapshot_with_tiles(&source, &imported.tiles)
}

/// 📤️ Writes the presentation as `kind`; a PNG export cuts its slides out of `picture`, else out of the embedded source.
pub fn export_presentation(snapshot: &PresentationSnapshot, kind: FileKind, picture: Option<&[u8]>) -> Result<Exported, String> {
    let (source, _) = presentation_working_scene(snapshot);
    let name = file_name(source_stem(&source), kind);
    let single = |bytes: Vec<u8>, notices: Vec<Notice>| Exported { files: vec![ExportedFile { name: name.clone(), media_type: kind.media_type(), bytes }], notices };
    match kind {
        FileKind::Json => Ok(single(crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::encode_json(snapshot), Vec::new())),
        FileKind::Txt => Ok(single(<PresentationSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot).into_bytes(), Vec::new())),
        FileKind::Png => {
            let embedded = data_url_picture(&source.src);
            let picture = picture.or(embedded.as_ref().map(|(_, bytes)| bytes.as_slice())).ok_or_else(|| "the source picture is only linked; open it to export the slides".to_string())?;
            slide_pictures(snapshot, picture)
        }
        _ => {
            let format = deck_format(kind).ok_or_else(|| "unsupported export format".to_string())?;
            let (deck, mut notices) = slide_deck(snapshot);
            let written = export_deck(&deck, format).map_err(|error| error.to_string())?;
            notices.extend(written.losses.iter().map(Notice::from));
            if format != DeckFormat::Pptx {
                notices.push(crops_notice());
            }
            Ok(single(written.bytes, notices))
        }
    }
}

/// 📥️ Reads the file `name`, its format taken from its extension.
pub fn import_presentation(name: &str, bytes: &[u8]) -> Result<Imported, String> {
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    let kind = FileKind::from_extension(extension).filter(|kind| FileKind::IMPORTS.contains(kind)).ok_or_else(|| format!("unsupported import format '{extension}'"))?;
    let native = |snapshot: PresentationSnapshot| {
        let (source, tiles) = presentation_working_scene(&snapshot);
        Imported { source: Some(source), tiles, notices: Vec::new() }
    };
    match kind {
        FileKind::Json => crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::decode_json(bytes).map(native),
        FileKind::Txt => {
            let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
            <PresentationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map(native).map_err(|error| error.to_string())
        }
        _ => {
            let format = deck_format(kind).ok_or_else(|| "unsupported import format".to_string())?;
            let read = import_deck(bytes, format).map_err(|error| error.to_string())?;
            let mut imported = tiles_of_deck(&read.deck, format == DeckFormat::Pptx);
            if format != DeckFormat::Pptx {
                imported.notices.push(crops_notice());
            }
            imported.notices.splice(0..0, read.losses.iter().map(Notice::from));
            Ok(imported)
        }
    }
}
//#endregion 🔖️Files

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
