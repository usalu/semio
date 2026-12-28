//! 🖼️ Renders the editable source of a raster pixel layer into a straight-alpha RGBA8 image, in bounded cancellable turns.
//! Shapes and glyph outlines share one pipeline: path segments are flattened, strokes are outlined, every outline is covered
//! with the shared anti-aliasing coverage job, the coverage of one paint is united and then composited once, as
//! [SVG painting](https://www.w3.org/TR/SVG11/painting.html) paints fill before stroke. The layer origin is pixel `(0, 0)`.

use semio_framework_2d_engine::PathSegment;
use semio_framework_2d_path_flatten::{PathFlattenInput, PathFlattenJob};
use semio_framework_2d_path_stroke::{StrokeContour, StrokeGeometryCap, StrokeGeometryJoin, StrokeGeometryStyle, StrokeOutlineInput, StrokeOutlineJob};
use semio_framework_2d_text_font::{AdmittedFont, FontOutlineLimits, StaticFontBytes};
use semio_framework_2d_text_font_catalog::FontCatalogAdmissionJob;
use semio_framework_2d_text_font_run::paragraph::{FontParagraph, FontParagraphCursor, ParagraphAlignment, ParagraphStyle};
use semio_framework_2d_text_font_shape_unicode::line_break::{AdmittedLineBreak, LineBreakDataAdmissionJob, LINE_BREAK_BYTES};
use semio_framework_2d_text_font_shape_unicode::{AdmittedUnicode, UnicodeDataAdmissionJob, UNICODE_BYTES};
use semio_framework_pixels::coverage::{CoverageInput, CoverageJob, CoverageMask, CoverageRule};
use semio_framework_pixels::editing::validate_extent;
use semio_framework_pixels::RasterImage;
use semio_framework_value::work::RetainedWorkLedger;
use semio_framework_value::{AuthoringWallet, RetainedAllocationEffect as Effect, RetainedCloneGrant};
use semio_s_artifact_raster_raster_content::{parse_content_color, RasterLayerContent, RasterShape, RasterStrokePosition, RasterTextAlignment, BOLD_FONT_WEIGHT, MAX_CONTENT_EXTENT, MAX_CONTENT_PIXELS, REGULAR_FONT_WEIGHT};
pub use semio_s_artifact_raster_raster_content::RasterContentFault;
use std::sync::{Arc, Mutex, OnceLock};

const TOLERANCE: f64 = 0.05;
const MITER_LIMIT: f64 = 4.0;
const UNBOXED_TEXT_WIDTH: f64 = 536_870_912.0;
const TURN_WORK: u64 = 1 << 40;
const GEOMETRY_STEPS: usize = 64;
const COVERAGE_STEPS: usize = 1024;
const PIXEL_STEPS: usize = 4096;
const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
/// 🅱️ Width a bold glyph gains, in font sizes; the strength [FreeType](https://freetype.org/freetype2/docs/reference/ft2-bitmap_handling.html) emboldens with.
const BOLD_STRENGTH: f64 = 1.0 / 24.0;

/// 🖼️ The rendered content and the position of its top-left pixel relative to the layer origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterContentImage {
    pub offset_x: i32,
    pub offset_y: i32,
    pub image: RasterImage,
}

/// 🚦️ What the job is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterContentPhase {
    Fonts,
    Layout,
    Outlining,
    Rasterizing,
    Compositing,
    Complete,
}

/// 📊️ Progress of the current phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RasterContentProgress {
    pub phase: RasterContentPhase,
    pub completed: usize,
    pub total: usize,
    pub done: bool,
}

struct TextData {
    unicode: AdmittedUnicode<StaticFontBytes>,
    line_break: AdmittedLineBreak<StaticFontBytes>,
}

type Fonts = Arc<Vec<AdmittedFont<StaticFontBytes>>>;

static TEXT_DATA: OnceLock<Arc<TextData>> = OnceLock::new();
static FONTS: Mutex<Vec<(&'static str, Fonts)>> = Mutex::new(Vec::new());

fn turn<R>(operation: impl FnOnce(&mut RetainedWorkLedger, &mut Effect<'_>) -> R) -> Result<R, RasterContentFault> {
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    AuthoringWallet::self_funded()
        .run_invoked(grant, TURN_WORK, |effect| {
            let mut work = RetainedWorkLedger::new(grant);
            operation(&mut work, effect)
        })
        .map_err(|_| RasterContentFault::Render)?
        .map(|done| done.output)
        .ok_or(RasterContentFault::Render)
}

fn limits() -> FontOutlineLimits {
    FontOutlineLimits { max_glyphs: 65536, max_work: 1_000_000_000, ..Default::default() }
}

struct Item {
    segments: Vec<PathSegment>,
    paint: usize,
    stroke: Option<f64>,
    filled: bool,
    shift: f64,
    clip: bool,
}

struct Outline {
    paint: usize,
    clip: bool,
    contours: Vec<Vec<[f64; 2]>>,
    bounds: [f64; 4],
}

impl Outline {
    fn new(paint: usize, clip: bool, contours: Vec<Vec<[f64; 2]>>) -> Option<Self> {
        let bounds = contours.iter().flatten().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], [x, y]| [a.min(*x), b.min(*y), c.max(*x), d.max(*y)]);
        (bounds[0] < bounds[2] && bounds[1] < bounds[3]).then_some(Self { paint, clip, contours, bounds })
    }
}

/// 🅱️ Turns the contours of one glyph so that its total signed area is positive, the orientation of stroke outlines,
/// and the nonzero winding of both together is their union.
fn oriented(mut contours: Vec<Vec<[f64; 2]>>) -> Vec<Vec<[f64; 2]>> {
    let area: f64 = contours.iter().map(|points| points.iter().zip(points.iter().cycle().skip(1)).map(|([x0, y0], [x1, y1])| (x0 - points[0][0]) * (y1 - points[0][1]) - (y0 - points[0][1]) * (x1 - points[0][0])).sum::<f64>()).sum();
    if area < 0.0 {
        contours.iter_mut().for_each(|points| points.reverse());
    }
    contours
}

struct Canvas {
    left: i32,
    top: i32,
    width: usize,
    pixels: Vec<u8>,
    mask: Vec<u8>,
    clip: Vec<u8>,
}

enum Stage {
    Unicode(Box<UnicodeDataAdmissionJob<StaticFontBytes>>),
    LineBreak(Box<(Option<AdmittedUnicode<StaticFontBytes>>, LineBreakDataAdmissionJob<StaticFontBytes>)>),
    Fonts(Option<Box<FontCatalogAdmissionJob>>),
    Paragraph(Option<Box<FontParagraphCursor>>),
    Glyphs(Box<FontParagraph>, usize),
    Outline,
    Flatten(Box<PathFlattenJob>),
    Stroke(Box<StrokeOutlineJob>, Vec<Vec<[f64; 2]>>),
    Canvas,
    Cover,
    Coverage(Box<CoverageJob>, [i32; 2]),
    Merge(CoverageMask, [i32; 2], usize),
    Composite(usize),
    Done,
}

/// ⚙️ One cancellable render of one content; advance it until `done`, then take the image.
pub struct RasterContentRenderJob {
    content: RasterLayerContent,
    text: Box<str>,
    face: &'static str,
    fonts: Option<Fonts>,
    paints: Vec<[u8; 4]>,
    items: Vec<Item>,
    outlines: Vec<Outline>,
    canvas: Option<Canvas>,
    stage: Option<Stage>,
    item: usize,
    outline: usize,
    paint: usize,
    fault: Option<RasterContentFault>,
    position: RasterStrokePosition,
}

fn rectangle_segments([x, y, width, height]: [f64; 4], radius: f64) -> Vec<PathSegment> {
    let radius = radius.min(width / 2.0).min(height / 2.0);
    if radius <= 0.0 {
        return vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close];
    }
    let arc = |to: [f64; 2]| PathSegment::Arc { rx: radius, ry: radius, rotation: 0.0, large_arc: false, sweep: true, to };
    vec![
        PathSegment::Move { to: [x + radius, y] },
        PathSegment::Line { to: [x + width - radius, y] },
        arc([x + width, y + radius]),
        PathSegment::Line { to: [x + width, y + height - radius] },
        arc([x + width - radius, y + height]),
        PathSegment::Line { to: [x + radius, y + height] },
        arc([x, y + height - radius]),
        PathSegment::Line { to: [x, y + radius] },
        arc([x + radius, y]),
        PathSegment::Close,
    ]
}

fn shape_segments(shape: &RasterShape) -> Vec<PathSegment> {
    match shape {
        RasterShape::Rectangle { x, y, width, height } => rectangle_segments([*x, *y, *width, *height], 0.0),
        RasterShape::RoundedRectangle { x, y, width, height, radius } => rectangle_segments([*x, *y, *width, *height], *radius),
        RasterShape::Ellipse { x, y, width, height } => {
            let (rx, ry) = (width / 2.0, height / 2.0);
            let arc = |to: [f64; 2]| PathSegment::Arc { rx, ry, rotation: 0.0, large_arc: false, sweep: true, to };
            vec![PathSegment::Move { to: [x + width, y + ry] }, arc([*x, y + ry]), arc([x + width, y + ry]), PathSegment::Close]
        }
        RasterShape::Line { x1, y1, x2, y2 } => vec![PathSegment::Move { to: [*x1, *y1] }, PathSegment::Line { to: [*x2, *y2] }],
        RasterShape::Polygon { points } => points
            .iter()
            .enumerate()
            .map(|(index, point)| if index == 0 { PathSegment::Move { to: [point.x, point.y] } } else { PathSegment::Line { to: [point.x, point.y] } })
            .chain([PathSegment::Close])
            .collect(),
    }
}

fn flatten(segments: Vec<PathSegment>, shift: f64) -> Stage {
    Stage::Flatten(Box::new(PathFlattenJob::new(PathFlattenInput { segments, transform: [1.0, 0.0, 0.0, 1.0, shift, 0.0], tolerance: TOLERANCE })))
}

impl RasterContentRenderJob {
    /// 📥️ Admits valid content; nothing is computed until the first [`Self::advance`].
    pub fn new(content: &RasterLayerContent) -> Result<Self, RasterContentFault> {
        content.validate()?;
        let mut paints = Vec::new();
        let mut items = Vec::new();
        let mut text: Box<str> = Box::default();
        let mut face = "";
        let mut position = RasterStrokePosition::Center;
        let stage = match content {
            RasterLayerContent::Text { text: authored, font_family, italic, color, .. } => {
                paints.push(parse_content_color(color)?);
                text = authored.as_str().into();
                face = font_family.face(*italic);
                match TEXT_DATA.get() {
                    Some(_) => Stage::Fonts(None),
                    None => Stage::Unicode(Box::new(UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES), limits().max_work))),
                }
            }
            RasterLayerContent::Shape { shape, fill, stroke } => {
                if let Some(fill) = fill.as_ref().filter(|_| !matches!(shape, RasterShape::Line { .. })) {
                    items.push(Item { segments: shape_segments(shape), paint: paints.len(), stroke: None, filled: true, shift: 0.0, clip: false });
                    paints.push(parse_content_color(fill)?);
                }
                if let Some(stroke) = stroke {
                    position = stroke.position;
                    let centred = position == RasterStrokePosition::Center;
                    items.push(Item { segments: shape_segments(shape), paint: paints.len(), stroke: Some(if centred { stroke.width } else { 2.0 * stroke.width }), filled: false, shift: 0.0, clip: false });
                    if !centred {
                        items.push(Item { segments: shape_segments(shape), paint: paints.len(), stroke: None, filled: true, shift: 0.0, clip: true });
                    }
                    paints.push(parse_content_color(&stroke.color)?);
                }
                Stage::Outline
            }
        };
        Ok(Self { content: content.clone(), text, face, fonts: None, paints, items, outlines: Vec::new(), canvas: None, stage: Some(stage), item: 0, outline: 0, paint: 0, fault: None, position })
    }

    /// ⏭️ Runs at most `budget` bounded turns.
    pub fn advance(&mut self, budget: usize) -> Result<RasterContentProgress, RasterContentFault> {
        if let Some(fault) = self.fault {
            return Err(fault);
        }
        for _ in 0..budget.max(1) {
            let Some(stage) = self.stage.take() else { return Err(RasterContentFault::Render) };
            if matches!(stage, Stage::Done) {
                self.stage = Some(stage);
                break;
            }
            match self.step(stage) {
                Ok(next) => self.stage = Some(next),
                Err(fault) => {
                    self.fault = Some(fault);
                    return Err(fault);
                }
            }
        }
        Ok(self.progress())
    }

    /// 🛑️ Releases every intermediate buffer; later calls answer [`RasterContentFault::Cancelled`].
    pub fn cancel(&mut self) {
        self.fault = Some(RasterContentFault::Cancelled);
        self.stage = None;
        self.canvas = None;
        self.items = Vec::new();
        self.outlines = Vec::new();
    }

    /// 📤️ Moves the finished image out once.
    pub fn take_result(&mut self) -> Result<RasterContentImage, RasterContentFault> {
        if let Some(fault) = self.fault {
            return Err(fault);
        }
        if !matches!(self.stage, Some(Stage::Done)) {
            return Err(RasterContentFault::Incomplete);
        }
        let canvas = self.canvas.take().ok_or(RasterContentFault::Incomplete)?;
        let height = canvas.mask.len() / canvas.width;
        Ok(RasterContentImage { offset_x: canvas.left, offset_y: canvas.top, image: RasterImage { width: canvas.width as u32, height: height as u32, pixels: canvas.pixels } })
    }

    fn progress(&self) -> RasterContentProgress {
        let (phase, completed, total) = match &self.stage {
            Some(Stage::Unicode(_)) => (RasterContentPhase::Fonts, 0, 3),
            Some(Stage::LineBreak(_)) => (RasterContentPhase::Fonts, 1, 3),
            Some(Stage::Fonts(_)) => (RasterContentPhase::Fonts, 2, 3),
            Some(Stage::Paragraph(_)) => (RasterContentPhase::Layout, 0, 1),
            Some(Stage::Glyphs(paragraph, at)) => (RasterContentPhase::Layout, *at, paragraph.glyphs.len()),
            Some(Stage::Outline | Stage::Flatten(_) | Stage::Stroke(..) | Stage::Canvas) => (RasterContentPhase::Outlining, self.item, self.items.len()),
            Some(Stage::Cover | Stage::Coverage(..) | Stage::Merge(..)) => (RasterContentPhase::Rasterizing, self.outline, self.outlines.len()),
            Some(Stage::Composite(at)) => (RasterContentPhase::Compositing, *at, self.canvas.as_ref().map_or(0, |canvas| canvas.mask.len())),
            Some(Stage::Done) | None => (RasterContentPhase::Complete, 1, 1),
        };
        RasterContentProgress { phase, completed, total, done: phase == RasterContentPhase::Complete }
    }

    fn step(&mut self, stage: Stage) -> Result<Stage, RasterContentFault> {
        let render = |_: &'static str| RasterContentFault::Render;
        Ok(match stage {
            Stage::Unicode(mut job) => {
                if !turn(|work, effect| job.advance(1, work, effect))?.map_err(render)?.done {
                    return Ok(Stage::Unicode(job));
                }
                let unicode = job.take_result().map_err(render)?;
                Stage::LineBreak(Box::new((Some(unicode), LineBreakDataAdmissionJob::new(StaticFontBytes(LINE_BREAK_BYTES), limits().max_work))))
            }
            Stage::LineBreak(mut admission) => {
                if !turn(|work, effect| admission.1.advance(1, work, effect))?.map_err(render)?.done {
                    return Ok(Stage::LineBreak(admission));
                }
                let line_break = admission.1.take_result().map_err(render)?;
                let unicode = admission.0.take().ok_or(RasterContentFault::Render)?;
                TEXT_DATA.get_or_init(|| Arc::new(TextData { unicode, line_break }));
                Stage::Fonts(None)
            }
            Stage::Fonts(None) => {
                let cached = FONTS.lock().map_err(|_| RasterContentFault::Render)?.iter().find(|(face, _)| *face == self.face).map(|(_, fonts)| fonts.clone());
                match cached {
                    Some(fonts) => self.paragraph(fonts)?,
                    None => Stage::Fonts(Some(Box::new(FontCatalogAdmissionJob::new(self.face, REGULAR_FONT_WEIGHT as u16, limits())))),
                }
            }
            Stage::Fonts(Some(mut job)) => {
                if !turn(|work, effect| job.advance(1, work, effect))?.map_err(render)?.done {
                    return Ok(Stage::Fonts(Some(job)));
                }
                let fonts = Arc::new(job.take_result().map_err(render)?);
                FONTS.lock().map_err(|_| RasterContentFault::Render)?.push((self.face, fonts.clone()));
                self.paragraph(fonts)?
            }
            Stage::Paragraph(Some(mut cursor)) => {
                let data = TEXT_DATA.get().ok_or(RasterContentFault::Render)?;
                let fonts = self.fonts.as_ref().ok_or(RasterContentFault::Render)?;
                let text = &self.text;
                if !turn(|work, effect| cursor.advance(text, fonts, &[], data.unicode.source.0, data.line_break.source.0, 1, work, effect))?.map_err(render)?.done {
                    return Ok(Stage::Paragraph(Some(cursor)));
                }
                Stage::Glyphs(Box::new(cursor.take_result().map_err(render)?), 0)
            }
            Stage::Paragraph(None) => return Err(RasterContentFault::Render),
            Stage::Glyphs(paragraph, at) => {
                let Some(glyph) = paragraph.glyphs.get(at).copied() else { return Ok(Stage::Outline) };
                if glyph.segment_count > 0 {
                    let segments = (glyph.segment_start..glyph.segment_start + glyph.segment_count).map(|index| paragraph.segments.get(index).cloned().ok_or(RasterContentFault::Render)).collect::<Result<Vec<_>, _>>()?;
                    let bold = self.bold();
                    self.items.push(Item { segments, paint: 0, stroke: bold, filled: true, shift: bold.map_or(0.0, |width| width / 2.0), clip: false });
                }
                Stage::Glyphs(paragraph, at + 1)
            }
            Stage::Outline => match self.items.get_mut(self.item) {
                Some(item) => flatten(std::mem::take(&mut item.segments), item.shift),
                None => Stage::Canvas,
            },
            Stage::Flatten(mut job) => {
                if !turn(|work, effect| job.advance(GEOMETRY_STEPS, work, effect))?.map_err(|_| RasterContentFault::Render)?.done {
                    return Ok(Stage::Flatten(job));
                }
                let contours = job.result().map_err(|_| RasterContentFault::Render)?;
                let item = &self.items[self.item];
                match item.stroke {
                    Some(width) => {
                        let filled = if item.filled { oriented(contours.iter().map(|contour| contour.points.clone()).collect()) } else { Vec::new() };
                        let contours = contours.iter().map(|contour| StrokeContour { points: contour.points.clone(), closed: contour.closed }).collect();
                        let style = StrokeGeometryStyle { width, cap: StrokeGeometryCap::Butt, join: StrokeGeometryJoin::Miter, miter_limit: MITER_LIMIT, dash: Vec::new(), dash_offset: 0.0 };
                        Stage::Stroke(Box::new(StrokeOutlineJob::new(StrokeOutlineInput { contours, transform: IDENTITY, tolerance: TOLERANCE, style })), filled)
                    }
                    None => {
                        self.outlines.extend(Outline::new(item.paint, item.clip, contours.iter().map(|contour| contour.points.clone()).collect()));
                        self.item += 1;
                        Stage::Outline
                    }
                }
            }
            Stage::Stroke(mut job, mut filled) => {
                if !turn(|work, effect| job.advance(GEOMETRY_STEPS, work, effect))?.map_err(|_| RasterContentFault::Render)?.done {
                    return Ok(Stage::Stroke(job, filled));
                }
                filled.extend(job.result().map_err(|_| RasterContentFault::Render)?.iter().cloned());
                self.outlines.extend(Outline::new(self.items[self.item].paint, false, filled));
                self.item += 1;
                Stage::Outline
            }
            Stage::Canvas => {
                if self.outlines.is_empty() {
                    return Err(RasterContentFault::NothingVisible);
                }
                let [a, b, c, d] = self.outlines.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], outline| [a.min(outline.bounds[0]), b.min(outline.bounds[1]), c.max(outline.bounds[2]), d.max(outline.bounds[3])]);
                let (left, top) = (a.floor(), b.floor());
                let (width, height) = (c.ceil() - left, d.ceil() - top);
                if width > MAX_CONTENT_EXTENT || height > MAX_CONTENT_EXTENT || width * height > MAX_CONTENT_PIXELS as f64 || left.abs() > 1e9 || top.abs() > 1e9 {
                    return Err(RasterContentFault::CanvasTooLarge);
                }
                let count = validate_extent(width as u32, height as u32).map_err(|_| RasterContentFault::CanvasTooLarge)?;
                self.canvas = Some(Canvas { left: left as i32, top: top as i32, width: width as usize, pixels: vec![0; count * 4], mask: vec![0; count], clip: if self.position == RasterStrokePosition::Center { Vec::new() } else { vec![0; count] } });
                Stage::Cover
            }
            Stage::Cover => {
                let canvas = self.canvas.as_ref().ok_or(RasterContentFault::Render)?;
                let (left, top) = (canvas.left, canvas.top);
                match self.outlines.get_mut(self.outline).filter(|outline| outline.paint == self.paint) {
                    Some(outline) => {
                        let [a, b, c, d] = outline.bounds;
                        let (x, y) = (a.floor(), b.floor());
                        let input = CoverageInput { width: (c.ceil() - x) as u32, height: (d.ceil() - y) as u32, transform: [1.0, 0.0, 0.0, 1.0, -x, -y], rule: CoverageRule::NonZero, contours: std::mem::take(&mut outline.contours) };
                        Stage::Coverage(Box::new(CoverageJob::new(input)), [x as i32 - left, y as i32 - top])
                    }
                    None => Stage::Composite(0),
                }
            }
            Stage::Coverage(mut job, origin) => {
                let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
                let mut work = RetainedWorkLedger::new(grant);
                let mut allocation = None;
                if !job.advance(COVERAGE_STEPS, &mut work, &mut allocation).map_err(|_| RasterContentFault::Render)?.done {
                    return Ok(Stage::Coverage(job, origin));
                }
                Stage::Merge(job.result().map_err(|_| RasterContentFault::Render)?.clone(), origin, 0)
            }
            Stage::Merge(mask, [dx, dy], at) => {
                let clip = self.outlines[self.outline].clip;
                let canvas = self.canvas.as_mut().ok_or(RasterContentFault::Render)?;
                let end = mask.coverage.len().min(at + PIXEL_STEPS);
                let plane = if clip { &mut canvas.clip } else { &mut canvas.mask };
                for index in at..end {
                    let coverage = u32::from(mask.coverage[index]);
                    if coverage > 0 {
                        let x = index % mask.width as usize + dx as usize;
                        let y = index / mask.width as usize + dy as usize;
                        let target = &mut plane[y * canvas.width + x];
                        let united = u32::from(*target) + coverage - (u32::from(*target) * coverage + 127) / 255;
                        *target = united as u8;
                    }
                }
                if end < mask.coverage.len() {
                    Stage::Merge(mask, [dx, dy], end)
                } else {
                    self.outline += 1;
                    Stage::Cover
                }
            }
            Stage::Composite(at) => {
                let color = self.paints[self.paint];
                let canvas = self.canvas.as_mut().ok_or(RasterContentFault::Render)?;
                let end = canvas.mask.len().min(at + PIXEL_STEPS);
                let clipped = !canvas.clip.is_empty() && self.paint + 1 == self.paints.len();
                for index in at..end {
                    let mut coverage = std::mem::take(&mut canvas.mask[index]);
                    if clipped {
                        let inside = if self.position == RasterStrokePosition::Inside { canvas.clip[index] } else { 255 - canvas.clip[index] };
                        coverage = ((u32::from(coverage) * u32::from(inside) + 127) / 255) as u8;
                    }
                    composite(&mut canvas.pixels[index * 4..index * 4 + 4], color, coverage);
                }
                if end < canvas.mask.len() {
                    Stage::Composite(end)
                } else {
                    self.paint += 1;
                    if self.paint < self.paints.len() {
                        Stage::Cover
                    } else {
                        Stage::Done
                    }
                }
            }
            Stage::Done => Stage::Done,
        })
    }

    /// 🅱️ The outline width that emboldens the glyphs, `None` for regular text and shapes.
    fn bold(&self) -> Option<f64> {
        match &self.content {
            RasterLayerContent::Text { size, weight, .. } if *weight == BOLD_FONT_WEIGHT => Some(size * BOLD_STRENGTH),
            _ => None,
        }
    }

    fn paragraph(&mut self, fonts: Fonts) -> Result<Stage, RasterContentFault> {
        let data = TEXT_DATA.get().ok_or(RasterContentFault::Render)?;
        let RasterLayerContent::Text { size, alignment, line_height, box_width, .. } = &self.content else { return Err(RasterContentFault::Render) };
        let factor = alignment.factor();
        let (width, left) = box_width.map_or((UNBOXED_TEXT_WIDTH, -UNBOXED_TEXT_WIDTH * factor), |width| (width, 0.0));
        let alignment = match alignment {
            RasterTextAlignment::Left => ParagraphAlignment::Left,
            RasterTextAlignment::Center => ParagraphAlignment::Center,
            RasterTextAlignment::Right => ParagraphAlignment::Right,
        };
        let style = ParagraphStyle { width, origin: [left, 0.0], size: *size, line_height: size * line_height, tracking: self.bold().unwrap_or(0.0), alignment };
        let cursor = FontParagraphCursor::new(&self.text, fonts.len(), style, &[], limits(), data.unicode.layout, data.line_break.layout);
        self.fonts = Some(fonts);
        Ok(Stage::Paragraph(Some(Box::new(cursor))))
    }
}

/// 🌓️ Source-over of one paint at one coverage onto a straight-alpha pixel.
fn composite(pixel: &mut [u8], [red, green, blue, alpha]: [u8; 4], coverage: u8) {
    let source = (u32::from(alpha) * u32::from(coverage) + 127) / 255;
    if source == 0 {
        return;
    }
    let below = u32::from(pixel[3]) * (255 - source);
    let total = source * 255 + below;
    for (channel, value) in pixel.iter_mut().zip([red, green, blue]) {
        *channel = ((u32::from(value) * source * 255 + u32::from(*channel) * below + total / 2) / total) as u8;
    }
    pixel[3] = ((total + 127) / 255) as u8;
}

/// 🎨️ Renders content in one blocking call.
pub fn render_raster_content(content: &RasterLayerContent) -> Result<RasterContentImage, RasterContentFault> {
    let mut job = RasterContentRenderJob::new(content)?;
    while !job.advance(PIXEL_STEPS)?.done {}
    job.take_result()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🖊️stroke-position/🦀️.rs"]
mod stroke_position_tests;
