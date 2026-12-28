//! 🔤️ Editable vector source of a raster pixel layer: one text block or one shape.
//! The rendered RGBA image of the content is stored as the layer image; this record keeps it editable.

/// 📏️ Longest authored text in UTF-8 bytes.
pub const MAX_TEXT_BYTES: usize = 4096;
/// 📏️ Smallest authored font size in layer pixels.
pub const MIN_TEXT_SIZE: f64 = 1.0;
/// 📏️ Largest authored font size in layer pixels.
pub const MAX_TEXT_SIZE: f64 = 1024.0;
/// 📏️ Smallest authored line advance in font sizes.
pub const MIN_LINE_HEIGHT: f64 = 0.5;
/// 📏️ Largest authored line advance in font sizes.
pub const MAX_LINE_HEIGHT: f64 = 4.0;
/// 📏️ Largest authored magnitude of a coordinate, box width or corner radius in layer pixels.
pub const MAX_CONTENT_EXTENT: f64 = 16384.0;
/// 📏️ Largest authored stroke width in layer pixels.
pub const MAX_STROKE_WIDTH: f64 = 1024.0;
/// 📏️ Fewest points of a polygon.
pub const MIN_POLYGON_POINTS: usize = 3;
/// 📏️ Most points of a polygon.
pub const MAX_POLYGON_POINTS: usize = 1024;
/// 📏️ Most pixels of a rendered content image.
pub const MAX_CONTENT_PIXELS: u64 = 16 * 1024 * 1024;
/// ⚖️ The weight of the shipped font files.
pub const REGULAR_FONT_WEIGHT: u32 = 400;
/// 🅱️ The synthetically emboldened weight.
pub const BOLD_FONT_WEIGHT: u32 = 700;
/// ⚖️ Every weight in the order pickers offer them.
pub const CONTENT_FONT_WEIGHTS: [u32; 2] = [REGULAR_FONT_WEIGHT, BOLD_FONT_WEIGHT];
/// 📏️ Fewest sides of a regular polygon.
pub const MIN_POLYGON_SIDES: u32 = 3;
/// 📏️ Most sides of a regular polygon.
pub const MAX_POLYGON_SIDES: u32 = 64;
/// 📏️ Sides of a regular polygon nobody stated a count for.
pub const DEFAULT_POLYGON_SIDES: u32 = 3;

/// 🔤️ One shipped font family; the same families the drawing plugin offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterFontFamily {
    #[default]
    Anta,
    KellySlab,
    ShareTechMono,
    NotoEmoji,
    LibertinusSerif,
}

impl RasterFontFamily {
    /// 📇️ Every family in the order pickers offer them.
    pub const ALL: [Self; 5] = [Self::Anta, Self::KellySlab, Self::ShareTechMono, Self::NotoEmoji, Self::LibertinusSerif];

    /// 🏷️ The wire name shared by every encoding.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Anta => "anta",
            Self::KellySlab => "kellySlab",
            Self::ShareTechMono => "shareTechMono",
            Self::NotoEmoji => "notoEmoji",
            Self::LibertinusSerif => "libertinusSerif",
        }
    }

    /// 𝑰 Whether the family ships an italic face.
    pub const fn has_italic(self) -> bool {
        matches!(self, Self::LibertinusSerif)
    }

    /// 🔤️ Font catalogue name of the upright or italic face.
    pub const fn face(self, italic: bool) -> &'static str {
        match (self, italic) {
            (Self::Anta, _) => "Anta",
            (Self::KellySlab, _) => "Kelly Slab",
            (Self::ShareTechMono, _) => "Share Tech Mono",
            (Self::NotoEmoji, _) => "Noto Emoji",
            (Self::LibertinusSerif, false) => "Libertinus Serif",
            (Self::LibertinusSerif, true) => "Libertinus Serif Italic",
        }
    }
}

/// ↔️ Horizontal placement of every line against the layer origin or inside the text box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterTextAlignment {
    #[default]
    Left,
    Center,
    Right,
}

impl RasterTextAlignment {
    /// ↔️ Share of the free width that precedes a line.
    pub const fn factor(self) -> f64 {
        match self {
            Self::Left => 0.0,
            Self::Center => 0.5,
            Self::Right => 1.0,
        }
    }
}

impl RasterTextAlignment {
    /// 📇️ Every alignment in the order pickers offer them.
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    /// 🏷️ The wire name shared by every encoding.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// 📍️ One polygon vertex in layer-local pixels.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterPoint {
    pub x: f64,
    pub y: f64,
}

/// 🧭️ Where a stroke lies against the shape outline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RasterStrokePosition {
    Inside,
    #[default]
    Center,
    Outside,
}

impl RasterStrokePosition {
    /// 📇️ Every position in the order pickers offer them.
    pub const ALL: [Self; 3] = [Self::Inside, Self::Center, Self::Outside];

    /// 🏷️ The wire name shared by every encoding.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Inside => "inside",
            Self::Center => "center",
            Self::Outside => "outside",
        }
    }
}

/// 🖊️ An outline: colour `#rrggbbaa`, width in layer pixels and position against the shape; butt caps and miter joins (limit 4).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterStroke {
    pub color: String,
    pub width: f64,
    #[value(default)]
    pub position: RasterStrokePosition,
}

/// 🔷️ Shape geometry in layer-local pixels.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub enum RasterShape {
    Rectangle { x: f64, y: f64, width: f64, height: f64 },
    RoundedRectangle { x: f64, y: f64, width: f64, height: f64, radius: f64 },
    Ellipse { x: f64, y: f64, width: f64, height: f64 },
    Line { x1: f64, y1: f64, x2: f64, y2: f64 },
    Polygon {
        #[dsl(table)]
        points: Vec<RasterPoint>,
    },
}

impl RasterShape {
    /// 📐️ `[min x, min y, max x, max y]` of the geometry without its stroke.
    pub fn bounds(&self) -> [f64; 4] {
        match self {
            Self::Rectangle { x, y, width, height } | Self::RoundedRectangle { x, y, width, height, .. } | Self::Ellipse { x, y, width, height } => [*x, *y, x + width, y + height],
            Self::Line { x1, y1, x2, y2 } => [x1.min(*x2), y1.min(*y2), x1.max(*x2), y1.max(*y2)],
            Self::Polygon { points } => points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], point| [a.min(point.x), b.min(point.y), c.max(point.x), d.max(point.y)]),
        }
    }

    /// ⬡️ The regular polygon of `sides` corners, first corner on top and clockwise, stretched so that its bounds are
    /// exactly `[x, y, x + width, y + height]`; `None` outside 3 to 64 sides.
    pub fn regular_polygon(sides: u32, [x, y, width, height]: [f64; 4]) -> Option<Self> {
        if !(MIN_POLYGON_SIDES..=MAX_POLYGON_SIDES).contains(&sides) {
            return None;
        }
        let unit: Vec<[f64; 2]> = (0..sides).map(|index| f64::from(index) / f64::from(sides) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2).map(|angle| [angle.cos(), angle.sin()]).collect();
        let [left, top, right, bottom] = unit.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], [u, v]| [a.min(*u), b.min(*v), c.max(*u), d.max(*v)]);
        let grid = |value: f64| (value * 1e6).round() / 1e6;
        Some(Self::Polygon { points: unit.iter().map(|[u, v]| RasterPoint { x: grid(x + (u - left) / (right - left) * width), y: grid(y + (v - top) / (bottom - top) * height) }).collect() })
    }

    /// 🧾️ The wire name of the kind and its numbers in declared order; polygon points interleave x and y.
    pub fn parts(&self) -> (&'static str, Vec<f64>) {
        match self {
            Self::Rectangle { x, y, width, height } => ("rectangle", vec![*x, *y, *width, *height]),
            Self::RoundedRectangle { x, y, width, height, radius } => ("roundedRectangle", vec![*x, *y, *width, *height, *radius]),
            Self::Ellipse { x, y, width, height } => ("ellipse", vec![*x, *y, *width, *height]),
            Self::Line { x1, y1, x2, y2 } => ("line", vec![*x1, *y1, *x2, *y2]),
            Self::Polygon { points } => ("polygon", points.iter().flat_map(|point| [point.x, point.y]).collect()),
        }
    }

    /// 🧩️ Rebuilds a shape from [`Self::parts`].
    pub fn from_parts(kind: &str, numbers: &[f64]) -> Option<Self> {
        Some(match (kind, numbers) {
            ("rectangle", &[x, y, width, height]) => Self::Rectangle { x, y, width, height },
            ("roundedRectangle", &[x, y, width, height, radius]) => Self::RoundedRectangle { x, y, width, height, radius },
            ("ellipse", &[x, y, width, height]) => Self::Ellipse { x, y, width, height },
            ("line", &[x1, y1, x2, y2]) => Self::Line { x1, y1, x2, y2 },
            ("polygon", numbers) if numbers.len() % 2 == 0 => Self::Polygon { points: numbers.chunks_exact(2).map(|pair| RasterPoint { x: pair[0], y: pair[1] }).collect() },
            _ => return None,
        })
    }

    fn validate(&self) -> Result<(), RasterContentFault> {
        let coordinate = |value: f64| value.is_finite() && value.abs() <= MAX_CONTENT_EXTENT;
        let extent = |value: f64| value > 0.0 && value <= MAX_CONTENT_EXTENT;
        let valid = match self {
            Self::Rectangle { x, y, width, height } | Self::Ellipse { x, y, width, height } => coordinate(*x) && coordinate(*y) && extent(*width) && extent(*height),
            Self::RoundedRectangle { x, y, width, height, radius } => coordinate(*x) && coordinate(*y) && extent(*width) && extent(*height) && *radius >= 0.0 && *radius <= MAX_CONTENT_EXTENT,
            Self::Line { x1, y1, x2, y2 } => [*x1, *y1, *x2, *y2].into_iter().all(coordinate) && (x1 != x2 || y1 != y2),
            Self::Polygon { points } => {
                if points.len() < MIN_POLYGON_POINTS || points.len() > MAX_POLYGON_POINTS {
                    return Err(RasterContentFault::PointCount);
                }
                points.iter().all(|point| coordinate(point.x) && coordinate(point.y))
            }
        };
        valid.then_some(()).ok_or(RasterContentFault::Geometry)
    }
}

/// 🧱️ The editable source a pixel layer renders its image from.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub enum RasterLayerContent {
    #[value(rename_all = "camelCase")]
    Text {
        text: String,
        font_family: RasterFontFamily,
        size: f64,
        weight: u32,
        italic: bool,
        alignment: RasterTextAlignment,
        color: String,
        line_height: f64,
        #[value(default, skip_serializing_if = "Option::is_none")]
        box_width: Option<f64>,
    },
    #[value(rename_all = "camelCase")]
    Shape {
        #[dsl(statements, block)]
        shape: RasterShape,
        #[value(default, skip_serializing_if = "Option::is_none")]
        fill: Option<String>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        #[dsl(block)]
        stroke: Option<RasterStroke>,
    },
}

/// 🚫️ Why content is refused or cannot be rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterContentFault {
    Color,
    TextEmpty,
    TextTooLong,
    Size,
    Weight,
    Italic,
    LineHeight,
    BoxWidth,
    Geometry,
    PointCount,
    StrokeWidth,
    StrokePosition,
    PaintMissing,
    CanvasTooLarge,
    NothingVisible,
    Cancelled,
    Incomplete,
    Render,
}

impl RasterContentFault {
    /// 🏷️ The refusal identifier the fault notices and fixtures name.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Color => "raster.content.color-invalid",
            Self::TextEmpty => "raster.content.text-empty",
            Self::TextTooLong => "raster.content.text-too-long",
            Self::Size => "raster.content.size-invalid",
            Self::Weight => "raster.content.weight-unsupported",
            Self::Italic => "raster.content.italic-unsupported",
            Self::LineHeight => "raster.content.line-height-invalid",
            Self::BoxWidth => "raster.content.box-width-invalid",
            Self::Geometry => "raster.content.geometry-invalid",
            Self::PointCount => "raster.content.point-count-invalid",
            Self::StrokeWidth => "raster.content.stroke-width-invalid",
            Self::StrokePosition => "raster.content.stroke-position-invalid",
            Self::PaintMissing => "raster.content.paint-missing",
            Self::CanvasTooLarge => "raster.content.canvas-too-large",
            Self::NothingVisible => "raster.content.nothing-visible",
            Self::Cancelled => "raster.content.cancelled",
            Self::Incomplete => "raster.content.incomplete",
            Self::Render => "raster.content.render-failed",
        }
    }
}

impl std::fmt::Display for RasterContentFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for RasterContentFault {}

/// 🎨️ Straight-alpha RGBA of a `#rrggbbaa` colour.
pub fn parse_content_color(value: &str) -> Result<[u8; 4], RasterContentFault> {
    let digits = value.strip_prefix('#').filter(|digits| digits.len() == 8 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or(RasterContentFault::Color)?;
    u32::from_str_radix(digits, 16).map(u32::to_be_bytes).map_err(|_| RasterContentFault::Color)
}

impl RasterLayerContent {
    /// 🔡️ Every string the content owns, for ownership accounting.
    pub fn texts(&self) -> impl Iterator<Item = &String> {
        match self {
            Self::Text { text, color, .. } => [Some(text), Some(color)],
            Self::Shape { fill, stroke, .. } => [fill.as_ref(), stroke.as_ref().map(|stroke| &stroke.color)],
        }
        .into_iter()
        .flatten()
    }

    /// 📍️ How many polygon vertices the content owns.
    pub fn point_count(&self) -> usize {
        match self {
            Self::Shape { shape: RasterShape::Polygon { points }, .. } => points.len(),
            _ => 0,
        }
    }

    /// 📏️ Heap bytes a copy of the content allocates.
    pub fn heap_bytes(&self) -> usize {
        self.texts().map(String::len).sum::<usize>() + self.point_count() * std::mem::size_of::<RasterPoint>()
    }

    /// ✅️ Admits only content whose every member lies in its range and whose image fits the pixel budget.
    pub fn validate(&self) -> Result<(), RasterContentFault> {
        match self {
            Self::Text { text, font_family, size, weight, italic, color, line_height, box_width, .. } => {
                if text.trim().is_empty() {
                    return Err(RasterContentFault::TextEmpty);
                }
                if text.len() > MAX_TEXT_BYTES {
                    return Err(RasterContentFault::TextTooLong);
                }
                if !(MIN_TEXT_SIZE..=MAX_TEXT_SIZE).contains(size) {
                    return Err(RasterContentFault::Size);
                }
                if !CONTENT_FONT_WEIGHTS.contains(weight) {
                    return Err(RasterContentFault::Weight);
                }
                if *italic && !font_family.has_italic() {
                    return Err(RasterContentFault::Italic);
                }
                if !(MIN_LINE_HEIGHT..=MAX_LINE_HEIGHT).contains(line_height) {
                    return Err(RasterContentFault::LineHeight);
                }
                if box_width.is_some_and(|width| !(width >= 1.0 && width <= MAX_CONTENT_EXTENT)) {
                    return Err(RasterContentFault::BoxWidth);
                }
                parse_content_color(color).map(drop)
            }
            Self::Shape { shape, fill, stroke } => {
                shape.validate()?;
                if stroke.is_none() && (fill.is_none() || matches!(shape, RasterShape::Line { .. })) {
                    return Err(RasterContentFault::PaintMissing);
                }
                if let Some(fill) = fill {
                    parse_content_color(fill)?;
                }
                if let Some(stroke) = stroke {
                    parse_content_color(&stroke.color)?;
                    if !(stroke.width > 0.0 && stroke.width <= MAX_STROKE_WIDTH) {
                        return Err(RasterContentFault::StrokeWidth);
                    }
                    if stroke.position != RasterStrokePosition::Center && matches!(shape, RasterShape::Line { .. }) {
                        return Err(RasterContentFault::StrokePosition);
                    }
                }
                let half = stroke.as_ref().map_or(0.0, |stroke| match stroke.position {
                    RasterStrokePosition::Inside => 0.0,
                    RasterStrokePosition::Center => stroke.width / 2.0,
                    RasterStrokePosition::Outside => stroke.width,
                });
                let [left, top, right, bottom] = shape.bounds();
                let width = (right + half).ceil() - (left - half).floor();
                let height = (bottom + half).ceil() - (top - half).floor();
                if width > MAX_CONTENT_EXTENT || height > MAX_CONTENT_EXTENT || width * height > MAX_CONTENT_PIXELS as f64 {
                    return Err(RasterContentFault::CanvasTooLarge);
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
