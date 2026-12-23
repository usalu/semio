//! 🔤️ Drawing text as glyph outlines from the engine's own shaped font runs, and the typed refusals and intake of the pdf and png painters.
//!
//! @see https://www.w3.org/TR/SVG11/text.html

use std::sync::OnceLock;

use semio_framework_2d::text::{drawing_text_lines, DrawingSourceTextMetadata, DrawingTextFamily, DRAWING_TEXT_LINE_HEIGHT};
use semio_framework_2d_engine::PathSegment as GlyphSegment;
use semio_framework_2d_text_font::{work::RetainedWorkLedger, AdmittedFont, FontOutlineLimits, FontProgress, StaticFontBytes};
use semio_framework_2d_text_font_catalog::FontCatalogAdmissionJob;
use semio_framework_2d_text_font_run::{FontOutlineRunCursor, FontRunStyle};
use semio_framework_2d_text_font_shape_unicode::{bidi::UnicodeBidiDirection, AdmittedUnicode, UnicodeDataAdmissionJob, UNICODE_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, sanitize_drawing, DrawingLossCode, Notice};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::Affine;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{PathSegment, SemioDrawingSnapshot};

/// 📏️ Size of text that declares none, the default of the svg renderers the painters are checked against.
pub const DRAWING_TEXT_DEFAULT_SIZE: f64 = 12.0;
const DRAWING_TEXT_DEFAULT_FAMILY: DrawingTextFamily = DrawingTextFamily::Anta;
const TURN_WORK: u64 = 1 << 20;
const TURN_ITEMS: usize = 256;
const STALLED_TURNS: u32 = 1024;
const TURN_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: TURN_ITEMS, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };

//#region 🔖️Refusal
/// 🚫️ Why a drawing has no sensible picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawingPaintRefusal {
    CanvasSize,
    NotFinite,
    TextEngine(String),
}

impl DrawingPaintRefusal {
    /// 🌐️ The refusal in every supported language, keyed by language code.
    pub fn messages(&self) -> [(&'static str, String); 2] {
        let (english, german) = match self {
            Self::CanvasSize => ("the canvas has no positive finite size".to_string(), "die Zeichenfläche hat keine positive endliche Größe".to_string()),
            Self::NotFinite => ("a colour, stroke width or coordinate is not a finite number".to_string(), "eine Farbe, Strichbreite oder Koordinate ist keine endliche Zahl".to_string()),
            Self::TextEngine(detail) => (format!("text layout failed: {detail}"), format!("der Textsatz ist fehlgeschlagen: {detail}")),
        };
        [("en", english), ("de", german)]
    }
}

impl std::fmt::Display for DrawingPaintRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [(first, english), (second, german)] = self.messages();
        write!(formatter, "{first}: {english}; {second}: {german}")
    }
}

impl std::error::Error for DrawingPaintRefusal {}

/// 🧼️ The drawing as both painters read it: values brought into range, non-finite input refused.
pub fn paintable_drawing(drawing: &SemioDrawingSnapshot, losses: &mut Vec<Notice>) -> Result<SemioDrawingSnapshot, DrawingPaintRefusal> {
    sanitize_drawing(drawing, losses).map_err(|_| DrawingPaintRefusal::NotFinite)
}
//#endregion 🔖️Refusal

//#region 🔖️Typography
/// 🔠️ The face a text node asks for: a shipped outline family, or one of the pdf standard fourteen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingTextFace {
    Shipped(DrawingTextFamily),
    Standard(&'static str),
}

/// 📐️ The resolved typography of one text node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingTextTypography {
    pub face: DrawingTextFace,
    pub size: f64,
    pub matrix: Affine,
}

/// 🧾️ Resolves family, size and transform; a family without a face becomes Anta and a size that is no length 12, both reported.
pub fn drawing_text_typography(metadata: Option<&DrawingSourceTextMetadata>, subject: &str, losses: &mut Vec<Notice>) -> DrawingTextTypography {
    let face = match metadata.and_then(|metadata| metadata.family.as_ref()) {
        None => DrawingTextFace::Shipped(DRAWING_TEXT_DEFAULT_FAMILY),
        Some(family) => {
            let name = family.as_str().split(',').next().unwrap_or_default().trim().trim_matches(['"', '\'']);
            match (DrawingTextFamily::parse(name), name.to_ascii_lowercase().as_str()) {
                (Some(shipped), _) => DrawingTextFace::Shipped(shipped),
                (None, "helvetica" | "arial" | "sans-serif") => DrawingTextFace::Standard("Helvetica"),
                (None, "times" | "times new roman" | "serif") => DrawingTextFace::Standard("Times-Roman"),
                (None, "courier" | "courier new" | "monospace") => DrawingTextFace::Standard("Courier"),
                _ => {
                    note_loss(losses, DrawingLossCode::FontSubstituted, family.as_str());
                    DrawingTextFace::Shipped(DRAWING_TEXT_DEFAULT_FAMILY)
                }
            }
        }
    };
    let size = match metadata.and_then(|metadata| metadata.size.as_ref()) {
        None => DRAWING_TEXT_DEFAULT_SIZE,
        Some(size) => size.as_unitless().or_else(|| {
            let expression = size.as_expression().unwrap_or_default().trim();
            let (number, factor) = match (expression.strip_suffix("px"), expression.strip_suffix("pt")) {
                (Some(number), _) => (number, 1.0),
                (None, Some(number)) => (number, 4.0 / 3.0),
                (None, None) => (expression, 1.0),
            };
            number.trim().parse::<f64>().ok().map(|value| value * factor)
        }).filter(|value| value.is_finite() && (0.0..=1e9).contains(value)).unwrap_or_else(|| {
            note_loss(losses, DrawingLossCode::TextSizeDefaulted, subject);
            DRAWING_TEXT_DEFAULT_SIZE
        }),
    };
    let matrix = metadata.and_then(|metadata| metadata.transform).map_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |matrix| matrix.as_array());
    DrawingTextTypography { face, size, matrix }
}

/// 📜️ The lines of a text node with their baselines, breaking at `\n`, `\r` and `\r\n`.
pub fn drawing_text_baselines(value: &str, at: SemioPoint2, size: f64) -> Vec<(String, SemioPoint2)> {
    drawing_text_lines(value).enumerate().map(|(index, line)| (line.replace('\t', " "), SemioPoint2 { x: at.x, y: at.y + index as f64 * size * DRAWING_TEXT_LINE_HEIGHT })).collect()
}
//#endregion 🔖️Typography

//#region 🔖️Outline
fn engine(detail: impl std::fmt::Display) -> DrawingPaintRefusal {
    DrawingPaintRefusal::TextEngine(detail.to_string())
}

fn turn<R>(operation: impl FnOnce(&mut RetainedWorkLedger, &mut RetainedAllocationEffect<'_>) -> R) -> Result<R, DrawingPaintRefusal> {
    let mut pumped = semio_framework_job::OriginalRetirementPump::new().turn(TURN_WORK, u64::MAX, || Some(0), TURN_GRANT).map_err(|_| engine("turn"))?;
    let done = pumped.with_effect(|effect| operation(&mut RetainedWorkLedger::new(TURN_GRANT), effect)).map_err(|_| engine("effect"))?;
    done.map(|(output, _)| output).ok_or_else(|| engine("work quote"))
}

fn drive(mut advance: impl FnMut(&mut RetainedWorkLedger, &mut RetainedAllocationEffect<'_>) -> Result<FontProgress, &'static str>) -> Result<(), DrawingPaintRefusal> {
    let mut last = 0;
    let mut stalled = 0;
    loop {
        let progress = turn(&mut advance)?.map_err(engine)?;
        if progress.done {
            return Ok(());
        }
        stalled = if progress.work == last { stalled + 1 } else { 0 };
        last = progress.work;
        if stalled == STALLED_TURNS {
            return Err(engine(progress.phase));
        }
    }
}

fn unicode() -> Result<&'static AdmittedUnicode<StaticFontBytes>, DrawingPaintRefusal> {
    static UNICODE: OnceLock<AdmittedUnicode<StaticFontBytes>> = OnceLock::new();
    if let Some(admitted) = UNICODE.get() {
        return Ok(admitted);
    }
    let mut job = UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES), 1_000_000_000);
    drive(|work, effect| job.advance(TURN_ITEMS, work, effect))?;
    let admitted = job.take_result().map_err(engine)?;
    Ok(UNICODE.get_or_init(|| admitted))
}

fn fonts(family: DrawingTextFamily) -> Result<&'static [AdmittedFont<StaticFontBytes>], DrawingPaintRefusal> {
    static FONTS: [OnceLock<Vec<AdmittedFont<StaticFontBytes>>>; 4] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let slot = &FONTS[DrawingTextFamily::ALL.iter().position(|candidate| *candidate == family).unwrap_or_default()];
    if let Some(admitted) = slot.get() {
        return Ok(admitted);
    }
    let mut job = FontCatalogAdmissionJob::new(family.as_str(), 400, FontOutlineLimits::default());
    drive(|work, effect| job.advance(TURN_ITEMS, work, effect))?;
    let admitted = job.take_result().map_err(engine)?;
    Ok(slot.get_or_init(|| admitted))
}

/// 🖋️ The glyph outlines of `value` anchored with its first baseline at `at`, in the coordinates of the text node
/// before its transform; a character the font lacks is painted as its missing-glyph box and reported.
pub fn drawing_text_outline(value: &str, at: SemioPoint2, size: f64, family: DrawingTextFamily, losses: &mut Vec<Notice>) -> Result<Vec<PathSegment>, DrawingPaintRefusal> {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return Err(DrawingPaintRefusal::NotFinite);
    }
    if size <= 0.0 || value.chars().all(char::is_whitespace) {
        return Ok(Vec::new());
    }
    let text = value.replace('\t', " ");
    let unicode = unicode()?;
    let fonts = fonts(family)?;
    let style = FontRunStyle { size, origin: [at.x, at.y - size], line_height: DRAWING_TEXT_LINE_HEIGHT, kerning: true, outlines: true };
    let mut job = FontOutlineRunCursor::new(&text, fonts.len(), style, FontOutlineLimits::default(), unicode.layout, unicode.source.0, &[], UnicodeBidiDirection::LeftToRight);
    drive(|work, effect| job.advance(&text, fonts, unicode.source.0, &[], TURN_ITEMS, work, effect))?;
    let run = job.take_result().map_err(engine)?;
    if run.glyphs.iter().any(|glyph| glyph.glyph == 0) {
        note_loss(losses, DrawingLossCode::GlyphMissing, value);
    }
    let point = |[x, y]: [f64; 2]| SemioPoint2 { x, y };
    run.segments
        .iter()
        .map(|segment| match segment {
            GlyphSegment::Move { to } => Ok(PathSegment::MoveTo { to: point(*to) }),
            GlyphSegment::Line { to } => Ok(PathSegment::LineTo { to: point(*to) }),
            GlyphSegment::Quad { ctrl, to } => Ok(PathSegment::QuadTo { c: point(*ctrl), to: point(*to) }),
            GlyphSegment::Close => Ok(PathSegment::Close),
            _ => Err(engine("unexpected glyph geometry")),
        })
        .collect()
}
//#endregion 🔖️Outline
