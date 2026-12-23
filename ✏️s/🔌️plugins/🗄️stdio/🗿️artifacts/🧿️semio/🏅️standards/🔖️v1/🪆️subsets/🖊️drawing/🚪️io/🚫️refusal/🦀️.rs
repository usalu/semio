//! 🚫️ The typed refusals and adjustments of the drawing file writers: only input without a sensible answer is refused, everything else
//! is written as closely as the format allows and each adjustment is reported.

use crate::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Loss
pub use semio_framework_diagnostic::notice::{notice_line, ItemNotice, Notice, Noticed};

/// 🩹️ What a writer had to adjust to still produce a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingLossCode {
    GradientFlattened,
    GradientStopOpacity,
    ClipIgnored,
    DashSegmented,
    CapJoinDropped,
    FillOutlined,
    OpacityComposed,
    ImageDropped,
    FontSubstituted,
    GlyphMissing,
    TextSizeDefaulted,
    TextSkipped,
    TextUnsearchable,
    RasterScaled,
    ColourClamped,
    StrokeWidthDropped,
    CharacterReplaced,
    StrokeUnevenScale,
    CanvasOmitted,
    TextLayoutDropped,
}

impl DrawingLossCode {
    /// 📚️ Every code.
    pub const ALL: [Self; 20] = [Self::GradientFlattened, Self::GradientStopOpacity, Self::ClipIgnored, Self::DashSegmented, Self::CapJoinDropped, Self::FillOutlined, Self::OpacityComposed, Self::ImageDropped, Self::FontSubstituted, Self::GlyphMissing, Self::TextSizeDefaulted, Self::TextSkipped, Self::TextUnsearchable, Self::RasterScaled, Self::ColourClamped, Self::StrokeWidthDropped, Self::CharacterReplaced, Self::StrokeUnevenScale, Self::CanvasOmitted, Self::TextLayoutDropped];

    /// 🔤️ The fixture key of this code.
    pub const fn key(self) -> &'static str {
        match self {
            Self::GradientFlattened => "gradientFlattened",
            Self::GradientStopOpacity => "gradientStopOpacity",
            Self::ClipIgnored => "clipIgnored",
            Self::DashSegmented => "dashSegmented",
            Self::CapJoinDropped => "capJoinDropped",
            Self::FillOutlined => "fillOutlined",
            Self::OpacityComposed => "opacityComposed",
            Self::ImageDropped => "imageDropped",
            Self::FontSubstituted => "fontSubstituted",
            Self::GlyphMissing => "glyphMissing",
            Self::TextSizeDefaulted => "textSizeDefaulted",
            Self::TextSkipped => "textSkipped",
            Self::TextUnsearchable => "textUnsearchable",
            Self::RasterScaled => "rasterScaled",
            Self::ColourClamped => "colourClamped",
            Self::StrokeWidthDropped => "strokeWidthDropped",
            Self::CharacterReplaced => "characterReplaced",
            Self::StrokeUnevenScale => "strokeUnevenScale",
            Self::CanvasOmitted => "canvasOmitted",
            Self::TextLayoutDropped => "textLayoutDropped",
        }
    }

    /// 💬️ The English and German sentences of this code.
    pub const fn sentences(self) -> (&'static str, &'static str) {
        match self {
            Self::GradientFlattened => ("a gradient is written as its average colour", "ein Farbverlauf wird als seine mittlere Farbe geschrieben"),
            Self::GradientStopOpacity => ("the opacities of the gradient stops are averaged", "die Deckkräfte der Verlaufsstufen werden gemittelt"),
            Self::ClipIgnored => ("a clip path is not applied, the shape is written whole", "ein Beschnittpfad wird nicht angewendet, die Form wird vollständig geschrieben"),
            Self::DashSegmented => ("dashes are written as separate line pieces", "Striche werden als einzelne Linienstücke geschrieben"),
            Self::CapJoinDropped => ("line caps and joins are not stored in this format", "Linienenden und Linienverbindungen werden in diesem Format nicht gespeichert"),
            Self::FillOutlined => ("a filled area is written as its outline", "eine gefüllte Fläche wird als ihr Umriss geschrieben"),
            Self::OpacityComposed => ("transparency is mixed with white", "Transparenz wird mit Weiß gemischt"),
            Self::ImageDropped => ("an image is left out", "ein Bild wird weggelassen"),
            Self::FontSubstituted => ("a font is replaced by Anta", "eine Schrift wird durch Anta ersetzt"),
            Self::GlyphMissing => ("the font lacks a character of this text", "der Schrift fehlt ein Zeichen dieses Textes"),
            Self::TextSizeDefaulted => ("a text size that is no absolute length is written at the default size", "eine Schriftgröße, die keine absolute Länge ist, wird in der Standardgröße geschrieben"),
            Self::TextSkipped => ("a text without any area is left out", "ein Text ohne jede Fläche wird weggelassen"),
            Self::TextUnsearchable => ("this text is drawn but cannot be searched or selected", "dieser Text wird gezeichnet, kann aber nicht gesucht oder markiert werden"),
            Self::RasterScaled => ("the picture is scaled down to the largest raster edge", "das Bild wird auf die größte Rasterkante verkleinert"),
            Self::ColourClamped => ("a colour or opacity is limited to the range 0 to 1", "eine Farbe oder Deckkraft wird auf den Bereich 0 bis 1 begrenzt"),
            Self::StrokeWidthDropped => ("a stroke of negative width is left out", "ein Strich mit negativer Breite wird weggelassen"),
            Self::CharacterReplaced => ("a character the format cannot carry is replaced", "ein Zeichen, das das Format nicht darstellen kann, wird ersetzt"),
            Self::StrokeUnevenScale => ("a stroke under an uneven scale or skew is written with its average width", "ein Strich unter ungleicher Skalierung oder Scherung wird mit seiner mittleren Breite geschrieben"),
            Self::CanvasOmitted => ("the drawing has no canvas size, none is written", "die Zeichnung hat keine Seitengröße, es wird keine geschrieben"),
            Self::TextLayoutDropped => ("the size and rotation of a text are not stored in this format", "Größe und Drehung eines Textes werden in diesem Format nicht gespeichert"),
        }
    }
}

impl DrawingLossCode {
    /// 📣️ The shared notice of this adjustment about `subject`, the first layer, style or text it concerns.
    pub fn notice(self, subject: &str) -> Notice {
        let (en, de) = self.sentences();
        Notice::new(&format!("export.{}", self.key()), &[("subject", subject.to_string())], format!("{en}: {subject}"), format!("{de}: {subject}"))
    }
}

/// 📝️ Records `code` once per export, keeping the first subject it concerned.
pub fn note_loss(notices: &mut Vec<Notice>, code: DrawingLossCode, subject: &str) {
    let notice = code.notice(subject);
    if !notices.iter().any(|held| held.code == notice.code) {
        notices.push(notice);
    }
}

/// 📣️ All notices as one host message that names both languages, `None` when the file is exact.
pub fn bilingual_line(notices: &[Notice]) -> Option<String> {
    let found: Vec<ItemNotice> = notices.iter().map(|notice| ItemNotice { item: Vec::new(), notice: notice.clone() }).collect();
    Some(format!("en: {} | de: {}", notice_line(&found, "en")?, notice_line(&found, "de")?))
}
//#endregion 🔖️Loss

/// 🏷️ Why a drawing has no sensible file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingRefusalCode {
    NotFinite,
}

impl DrawingRefusalCode {
    /// 🔤️ The fixture key of this code.
    pub const fn key(self) -> &'static str {
        match self {
            Self::NotFinite => "notFinite",
        }
    }

    /// 💬️ The English and German sentences of this code.
    pub const fn sentences(self) -> (&'static str, &'static str) {
        match self {
            Self::NotFinite => ("a coordinate or size is not a finite number", "eine Koordinate oder Größe ist keine endliche Zahl"),
        }
    }
}

/// 🚫️ One refusal: its code and the layer or text it concerns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingExportRefusal {
    pub code: DrawingRefusalCode,
    pub subject: String,
}

impl DrawingExportRefusal {
    /// 🌱️ A refusal of `code` concerning `subject`.
    pub fn new(code: DrawingRefusalCode, subject: impl Into<String>) -> Self {
        Self { code, subject: subject.into() }
    }

    /// 💬️ The refusal worded in every supported language.
    pub fn label(&self) -> LocalizedLabel {
        let (en, de) = self.code.sentences();
        LocalizedLabel::native(&format!("{en}: {}", self.subject), &format!("{de}: {}", self.subject))
    }
}

impl std::fmt::Display for DrawingExportRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (en, de) = self.code.sentences();
        write!(formatter, "drawing export refused [{}] en: {en}: {subject} | de: {de}: {subject}", self.code.key(), subject = self.subject)
    }
}

/// 🔤️ Whether XML 1.0 can carry `character` at all, escaped or not.
pub fn is_xml_character(character: char) -> bool {
    matches!(character as u32, 9 | 10 | 13 | 0x20..=0xd7ff | 0xe000..=0xfffd | 0x10000..=0x10ffff)
}

fn finite(values: &[f64], subject: &str) -> Result<(), DrawingExportRefusal> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or_else(|| DrawingExportRefusal::new(DrawingRefusalCode::NotFinite, subject))
}

fn carriable(text: &mut String, subject: &str, losses: &mut Vec<Notice>) {
    if !text.chars().all(is_xml_character) {
        *text = text.chars().map(|character| if is_xml_character(character) { character } else { '\u{fffd}' }).collect();
        note_loss(losses, DrawingLossCode::CharacterReplaced, subject);
    }
}

fn unit(color: &mut SemioRgba, subject: &str, losses: &mut Vec<Notice>) -> Result<(), DrawingExportRefusal> {
    finite(&[color.r, color.g, color.b, color.a].map(f64::from), subject)?;
    for channel in [&mut color.r, &mut color.g, &mut color.b, &mut color.a] {
        if !(0.0..=1.0).contains(channel) {
            *channel = channel.clamp(0.0, 1.0);
            note_loss(losses, DrawingLossCode::ColourClamped, subject);
        }
    }
    Ok(())
}

fn check_segment(segment: &PathSegment, subject: &str) -> Result<(), DrawingExportRefusal> {
    match segment {
        PathSegment::MoveTo { to } | PathSegment::LineTo { to } => finite(&[to.x, to.y], subject),
        PathSegment::CubicTo { c1, c2, to } => finite(&[c1.x, c1.y, c2.x, c2.y, to.x, to.y], subject),
        PathSegment::QuadTo { c, to } => finite(&[c.x, c.y, to.x, to.y], subject),
        PathSegment::ArcTo { rx, ry, x_rotation, to, .. } => finite(&[*rx, *ry, *x_rotation, to.x, to.y], subject),
        PathSegment::Close => Ok(()),
    }
}

fn sanitize_node(node: &mut DrawNode, subject: &str, losses: &mut Vec<Notice>) -> Result<(), DrawingExportRefusal> {
    match node {
        DrawNode::Path { segments, .. } => segments.iter().try_for_each(|segment| check_segment(segment, subject)),
        DrawNode::Text { value, at, metadata, .. } => {
            finite(&[at.x, at.y], subject)?;
            if let Some(m) = metadata.as_ref().and_then(|metadata| metadata.transform) {
                finite(&[m.a, m.b, m.c, m.d, m.e, m.f], subject)?;
            }
            carriable(value, subject, losses);
            Ok(())
        }
        DrawNode::Group { transform, children } => {
            finite(&crate::schema::geometry::semio_transform_affine(transform), subject)?;
            children.iter_mut().try_for_each(|child| sanitize_node(child, subject, losses))
        }
        DrawNode::Image { at, width, height, .. } => finite(&[at.x, at.y, *width, *height], subject),
    }
}

fn sanitize_style(style: &mut DrawStyle, losses: &mut Vec<Notice>) -> Result<(), DrawingExportRefusal> {
    let name = style.name.clone();
    for color in style.fill.iter_mut().chain(&mut style.stroke) {
        unit(color, &name, losses)?;
    }
    if let Some(width) = style.stroke_width {
        finite(&[width], &name)?;
        if width < 0.0 {
            style.stroke = None;
            style.stroke_width = None;
            note_loss(losses, DrawingLossCode::StrokeWidthDropped, &name);
        }
    }
    if let Some(opacity) = style.opacity {
        finite(&[f64::from(opacity)], &name)?;
        if !(0.0..=1.0).contains(&opacity) {
            style.opacity = Some(opacity.clamp(0.0, 1.0));
            note_loss(losses, DrawingLossCode::ColourClamped, &name);
        }
    }
    let Some(paint) = style.paint.as_mut() else { return Ok(()) };
    paint.clip.iter().try_for_each(|segment| check_segment(segment, &name))?;
    finite(&paint.dash, &name)?;
    paint.dash.retain(|length| *length >= 0.0);
    if paint.dash.iter().all(|length| *length == 0.0) {
        paint.dash.clear();
    }
    if let Some(limit) = paint.miter_limit {
        finite(&[limit], &name)?;
        paint.miter_limit = Some(limit.max(1.0));
    }
    if let Some(gradient) = paint.gradient.as_mut() {
        finite(&[gradient.start.x, gradient.start.y, gradient.end.x, gradient.end.y, gradient.radius], &name)?;
        if let Some(m) = gradient.transform {
            finite(&[m.a, m.b, m.c, m.d, m.e, m.f], &name)?;
        }
        let mut floor = 0.0_f64;
        for stop in &mut gradient.stops {
            finite(&[stop.offset], &name)?;
            floor = stop.offset.max(floor).min(1.0);
            stop.offset = floor;
            unit(&mut stop.color, &name, losses)?;
        }
    }
    Ok(())
}

/// 🧼️ The drawing as every writer paints it: non-finite numbers are refused, values outside their range are brought into it and reported.
pub fn sanitize_drawing(drawing: &SemioDrawingSnapshot, losses: &mut Vec<Notice>) -> Result<SemioDrawingSnapshot, DrawingExportRefusal> {
    let mut drawing = drawing.clone();
    finite(&[drawing.canvas.width, drawing.canvas.height], "canvas")?;
    if let Some(background) = drawing.canvas.background.as_mut() {
        unit(background, "canvas", losses)?;
    }
    for style in &mut drawing.styles {
        sanitize_style(style, losses)?;
    }
    for layer in &mut drawing.layers {
        carriable(&mut layer.id, "layer", losses);
        sanitize_node(&mut layer.root, &layer.id, losses)?;
    }
    Ok(drawing)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
