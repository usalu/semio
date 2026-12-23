//! 🚨️ Typed, bilingual refusals of the drawing kernel. See [`super`].

use super::*;

/// 📏️ Largest coordinate, size or matrix entry the kernel accepts; the path flatten and stroke engines share this bound.
pub const MAX_DRAWING_COORDINATE: f64 = 1e9;

/// 🗣️ Language of a drawing refusal message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingLanguage {
    En,
    De,
}

/// 🚫️ Why the kernel refused an input instead of building a wrong shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingRefusal {
    NonFinite(&'static str),
    OutOfRange(&'static str),
    NotPositive(&'static str),
    Negative(&'static str),
    PathStart,
    OpacityRange,
    TextOutline,
}

impl DrawingRefusal {
    /// 🔖️ Stable language-neutral code.
    pub fn code(self) -> &'static str {
        match self {
            Self::NonFinite(_) => "non-finite",
            Self::OutOfRange(_) => "out-of-range",
            Self::NotPositive(_) => "not-positive",
            Self::Negative(_) => "negative",
            Self::PathStart => "path-start",
            Self::OpacityRange => "opacity-range",
            Self::TextOutline => "text-outline",
        }
    }

    /// 💬️ The message in the requested language.
    pub fn message(self, language: DrawingLanguage) -> String {
        let (en, de) = match self {
            Self::NonFinite(field) => (format!("{field} must be a finite number"), format!("{field} muss eine endliche Zahl sein")),
            Self::OutOfRange(field) => (format!("{field} exceeds the drawing range of 1e9"), format!("{field} überschreitet den Zeichenbereich von 1e9")),
            Self::NotPositive(field) => (format!("{field} must be greater than zero"), format!("{field} muss größer als null sein")),
            Self::Negative(field) => (format!("{field} must not be negative"), format!("{field} darf nicht negativ sein")),
            Self::PathStart => ("a path needs a move followed by at least one segment".into(), "ein Pfad braucht einen Startpunkt und mindestens ein Segment".into()),
            Self::OpacityRange => ("opacity must lie between 0 and 1".into(), "die Deckkraft muss zwischen 0 und 1 liegen".into()),
            Self::TextOutline => ("text has no outline and cannot be a clip or boolean operand".into(), "Text hat keine Kontur und kann weder Zuschnitt noch boolescher Operand sein".into()),
        };
        match language {
            DrawingLanguage::En => en,
            DrawingLanguage::De => de,
        }
    }
}

impl fmt::Display for DrawingRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} / {}", self.message(DrawingLanguage::En), self.message(DrawingLanguage::De))
    }
}

impl std::error::Error for DrawingRefusal {}

impl From<DrawingRefusal> for semio_framework_2d::DrawingError {
    fn from(refusal: DrawingRefusal) -> Self {
        Self::InvalidInput(refusal.to_string())
    }
}

/// 🔢️ Refuses a number that is not finite or lies beyond [`MAX_DRAWING_COORDINATE`].
pub(super) fn number(field: &'static str, value: f64) -> Result<(), DrawingRefusal> {
    if !value.is_finite() {
        Err(DrawingRefusal::NonFinite(field))
    } else if value.abs() > MAX_DRAWING_COORDINATE {
        Err(DrawingRefusal::OutOfRange(field))
    } else {
        Ok(())
    }
}

/// 🔢️ Refuses any of several named numbers.
pub(super) fn numbers(values: &[(&'static str, f64)]) -> Result<(), DrawingRefusal> {
    values.iter().try_for_each(|(field, value)| number(field, *value))
}

/// ➕️ Refuses a size that is not strictly positive.
pub(super) fn positive(field: &'static str, value: f64) -> Result<(), DrawingRefusal> {
    number(field, value)?;
    if value > 0.0 { Ok(()) } else { Err(DrawingRefusal::NotPositive(field)) }
}

/// 0️⃣ Refuses a negative size; zero is a valid flat shape.
pub(super) fn non_negative(field: &'static str, value: f64) -> Result<(), DrawingRefusal> {
    number(field, value)?;
    if value < 0.0 { Err(DrawingRefusal::Negative(field)) } else { Ok(()) }
}

/// 📍️ Refuses a point list with a non-finite or out-of-range coordinate.
pub(super) fn points(values: &[semio_framework_2d::Vec2]) -> Result<(), DrawingRefusal> {
    values.iter().try_for_each(|[x, y]| numbers(&[("x", *x), ("y", *y)]))
}

/// 🛤️ Refuses a path segment with a non-finite or out-of-range number.
pub(super) fn segments(values: &[semio_framework_2d::PathSegment]) -> Result<(), DrawingRefusal> {
    use semio_framework_2d::PathSegment;
    values.iter().try_for_each(|segment| match *segment {
        PathSegment::Move { to } | PathSegment::Line { to } => points(&[to]),
        PathSegment::Quad { ctrl, to } => points(&[ctrl, to]),
        PathSegment::Cubic { ctrl1, ctrl2, to } => points(&[ctrl1, ctrl2, to]),
        PathSegment::Arc { rx, ry, rotation, to, .. } => {
            numbers(&[("rx", rx), ("ry", ry), ("rotation", rotation)])?;
            points(&[to])
        }
        PathSegment::Close => Ok(()),
    })
}

/// 🫥️ Refuses an opacity outside 0 to 1.
pub(super) fn opacity(value: f64) -> Result<(), DrawingRefusal> {
    number("opacity", value)?;
    if (0.0..=1.0).contains(&value) { Ok(()) } else { Err(DrawingRefusal::OpacityRange) }
}

/// 🎨️ Refuses a colour with a non-finite channel.
pub(super) fn color(value: [f64; 4]) -> Result<(), DrawingRefusal> {
    value.into_iter().try_for_each(|channel| number("color", channel))
}

/// 🌈️ Refuses gradient stops a renderer cannot take.
fn stops(values: &[GradientStop]) -> Result<(), DrawingRefusal> {
    values.iter().try_for_each(|stop| {
        number("offset", stop.offset)?;
        if stop.offset < 0.0 || stop.offset > 1.0 { return Err(DrawingRefusal::OutOfRange("offset")); }
        color(stop.color)
    })
}

/// 🪣️ Refuses a fill with non-finite geometry, a negative radius or bad stops.
pub(super) fn fill(value: &FillStyle) -> Result<(), DrawingRefusal> {
    match value {
        FillStyle::Solid { color: channels } => color(*channels),
        FillStyle::LinearGradient { x1, y1, x2, y2, stops: list } => {
            numbers(&[("x1", *x1), ("y1", *y1), ("x2", *x2), ("y2", *y2)])?;
            stops(list)
        }
        FillStyle::RadialGradient { cx, cy, r, stops: list } => {
            numbers(&[("cx", *cx), ("cy", *cy), ("r", *r)])?;
            if *r < 0.0 { return Err(DrawingRefusal::Negative("r")); }
            stops(list)
        }
    }
}

/// 🖌️ Refuses a stroke without a positive width or with a bad dash pattern.
pub(super) fn stroke(value: &StrokeStyle) -> Result<(), DrawingRefusal> {
    color(value.color)?;
    non_negative("width", value.width)?;
    value.dash.iter().try_for_each(|length| {
        number("dash", *length)?;
        if *length < 0.0 { Err(DrawingRefusal::Negative("dash")) } else { Ok(()) }
    })
}

/// 📐️ Refuses a composed transform that left the drawing range; flattening to a line or point is allowed.
pub(super) fn transform(value: Affine2D) -> Result<(), DrawingRefusal> {
    value.0.into_iter().try_for_each(|entry| number("transform", entry))
}
