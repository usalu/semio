//! 🎞️ Decks as PresentationML packages through the stdio pptx codec.

use crate::{deck_of, paragraphs, place, DocBlock, ExchangeError, PlaceholderKind, SemioPoint2, SemioPresentationSnapshot, Slide, SlideFrame, SlidePictureImage, SlideShape, SlideTableCell, SlideTableRow};
use semio_s_artifact_stdio_exchange_table::{LossKind, Losses};
use semio_s_artifact_stdio_pptx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_pptx;
use semio_s_artifact_stdio_pptx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_pptx;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::construction::deck::{build_deck_pptx, embeds_picture, read_deck_pptx, DeckMarker, DeckParagraph, DeckShape, DeckSkipped, DeckSlide};
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{PptxSnapshot, PptxTransform};

const PLACEHOLDER_TYPES: [&str; 16] = ["title", "body", "ctrTitle", "subTitle", "dt", "sldNum", "ftr", "hdr", "obj", "chart", "tbl", "clipArt", "dgm", "media", "sldImg", "pic"];

fn transform(frame: &SlideFrame, place: &str, losses: &mut Losses) -> PptxTransform {
    let values = [frame.origin.x, frame.origin.y, frame.width, frame.height];
    if values.iter().any(|value| !value.is_finite() || value.fract() != 0.0) {
        losses.add(LossKind::LayoutDropped, place);
    }
    let [x, y, cx, cy] = values.map(|value| value.round() as i64);
    PptxTransform { x, y, cx: cx.max(0), cy: cy.max(0) }
}

fn placeholder_type(kind: &PlaceholderKind, place: &str, losses: &mut Losses) -> String {
    match kind {
        PlaceholderKind::Title => "title",
        PlaceholderKind::Subtitle => "subTitle",
        PlaceholderKind::Body => "body",
        PlaceholderKind::Footer => "ftr",
        PlaceholderKind::SlideNumber => "sldNum",
        PlaceholderKind::DateTime => "dt",
        PlaceholderKind::Other { value } if PLACEHOLDER_TYPES.contains(&value.as_str()) => value,
        PlaceholderKind::Other { .. } => {
            losses.add(LossKind::LayoutDropped, place);
            "body"
        }
    }
    .to_string()
}

fn placeholder_kind(value: &str) -> PlaceholderKind {
    match value {
        "title" | "ctrTitle" => PlaceholderKind::Title,
        "subTitle" => PlaceholderKind::Subtitle,
        "body" => PlaceholderKind::Body,
        "ftr" => PlaceholderKind::Footer,
        "sldNum" => PlaceholderKind::SlideNumber,
        "dt" => PlaceholderKind::DateTime,
        other => PlaceholderKind::Other { value: other.to_string() },
    }
}

fn shape(source: &SlideShape, place: &str, losses: &mut Losses) -> Option<DeckShape> {
    Some(match source {
        SlideShape::TextBox { frame, blocks } => {
            let (placeholder, paragraphs) = match blocks.as_slice() {
                [DocBlock::Heading { level: 1, style_id: None, runs }] => (Some("title".to_string()), paragraphs::of(&[DocBlock::Paragraph { style_id: None, runs: runs.clone() }], place, losses)),
                _ => (None, paragraphs::of(blocks, place, losses)),
            };
            DeckShape::Text { frame: transform(frame, place, losses), placeholder, paragraphs }
        }
        SlideShape::Placeholder { frame, kind } => DeckShape::Text { frame: transform(frame, place, losses), placeholder: Some(placeholder_type(kind, place, losses)), paragraphs: Vec::new() },
        SlideShape::Picture { frame, image } => {
            if image.bytes.is_empty() || !embeds_picture(&image.mime) {
                losses.add(LossKind::ImageDropped, place);
                return None;
            }
            DeckShape::Picture { frame: transform(frame, place, losses), name: image.asset_id.clone(), content_type: image.mime.clone(), bytes: image.bytes.clone() }
        }
        SlideShape::Table { frame, rows } => {
            let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0);
            if columns == 0 {
                losses.add(LossKind::UnsupportedBlock, place);
                return None;
            }
            if rows.iter().any(|row| row.cells.len() != columns) {
                losses.add(LossKind::RaggedRowPadded, place);
            }
            let rows = rows.iter().map(|row| (0..columns).map(|column| row.cells.get(column).map(|cell| paragraphs::of(&cell.blocks, place, losses)).unwrap_or_default()).collect()).collect();
            DeckShape::Table { frame: transform(frame, place, losses), rows }
        }
    })
}

pub(crate) fn compose(deck: &SemioPresentationSnapshot, losses: &mut Losses) -> Result<PptxSnapshot, ExchangeError> {
    let slides: Vec<DeckSlide> = deck
        .slides
        .iter()
        .enumerate()
        .map(|(index, slide)| {
            let place = place(index);
            if slide.layout_id.is_some() {
                losses.add(LossKind::LayoutDropped, &place);
            }
            DeckSlide { shapes: slide.shapes.iter().filter_map(|source| shape(source, &place, losses)).collect(), notes: paragraphs::of(&slide.notes, &place, losses) }
        })
        .collect();
    build_deck_pptx(&slides).map_err(ExchangeError::new)
}

pub(crate) fn write(deck: &SemioPresentationSnapshot, losses: &mut Losses) -> Result<Vec<u8>, ExchangeError> {
    encode_pptx(&compose(deck, losses)?).map_err(ExchangeError::new)
}

fn frame(source: &PptxTransform) -> SlideFrame {
    SlideFrame { origin: SemioPoint2 { x: source.x as f64, y: source.y as f64 }, width: source.cx as f64, height: source.cy as f64 }
}

fn title(source: &[DeckParagraph]) -> Vec<DocBlock> {
    let mut runs = Vec::new();
    for (index, paragraph) in source.iter().enumerate() {
        let mut next: Vec<_> = paragraph.runs.iter().map(paragraphs::doc_run).collect();
        if index > 0 {
            match next.first_mut() {
                Some(first) => first.text.insert(0, '\n'),
                None => continue,
            }
        }
        runs.append(&mut next);
    }
    vec![DocBlock::Heading { level: 1, style_id: None, runs }]
}

fn slide_shape(source: DeckShape, place: &str, losses: &mut Losses) -> SlideShape {
    match source {
        DeckShape::Text { frame: position, placeholder, paragraphs: text } => {
            let frame = frame(&position);
            match placeholder.as_deref() {
                Some(kind) if text.is_empty() => SlideShape::Placeholder { frame, kind: placeholder_kind(kind) },
                Some("title" | "ctrTitle") => SlideShape::TextBox { frame, blocks: title(&text) },
                other => {
                    if other.is_some() {
                        losses.add(LossKind::LayoutDropped, place);
                    }
                    if text.iter().any(|paragraph| paragraph.marker == DeckMarker::Plain && paragraph.level > 0) {
                        losses.add(LossKind::ListFlattened, place);
                    }
                    SlideShape::TextBox { frame, blocks: paragraphs::tree(&text) }
                }
            }
        }
        DeckShape::Picture { frame: position, name, content_type, bytes } => SlideShape::Picture { frame: frame(&position), image: SlidePictureImage { asset_id: name, mime: content_type, bytes } },
        DeckShape::Table { frame: position, rows } => SlideShape::Table { frame: frame(&position), rows: rows.into_iter().map(|row| SlideTableRow { cells: row.into_iter().map(|cell| SlideTableCell { blocks: paragraphs::tree(&cell) }).collect() }).collect() },
    }
}

pub(crate) fn read(bytes: &[u8], losses: &mut Losses) -> Result<SemioPresentationSnapshot, ExchangeError> {
    lift(&decode_pptx(bytes).map_err(ExchangeError::new)?, losses)
}

pub(crate) fn lift(snapshot: &PptxSnapshot, losses: &mut Losses) -> Result<SemioPresentationSnapshot, ExchangeError> {
    let read = read_deck_pptx(snapshot).map_err(ExchangeError::new)?;
    for skip in &read.skipped {
        let kind = match skip.what {
            DeckSkipped::Graphic | DeckSkipped::Connector => LossKind::UnsupportedBlock,
            DeckSkipped::Group | DeckSkipped::MissingFrame | DeckSkipped::TemplateContent => LossKind::LayoutDropped,
            DeckSkipped::MergedCells => LossKind::MergedCellsSplit,
            DeckSkipped::LinkedPicture => LossKind::ImageDropped,
        };
        let place = if skip.what == DeckSkipped::TemplateContent { "masters and layouts".to_string() } else { place(skip.slide) };
        losses.add(kind, &place);
    }
    let slides = read
        .slides
        .into_iter()
        .enumerate()
        .map(|(index, slide)| {
            let place = place(index);
            Slide { id: format!("slide{}", index + 1), layout_id: None, shapes: slide.shapes.into_iter().map(|source| slide_shape(source, &place, losses)).collect(), notes: paragraphs::tree(&slide.notes) }
        })
        .collect();
    Ok(deck_of(slides))
}
