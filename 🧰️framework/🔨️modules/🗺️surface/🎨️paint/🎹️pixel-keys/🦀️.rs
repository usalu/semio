//! 🎹️ The host-independent part of the pixel keyboard: key vocabulary, pixel cursor, marquee, announcements, camera keys and the
//! stroke length limit, the same functions and payload shapes as `🧱️elements/🖌️Paint2dHost/✍️editing/⌨️keyboard/🟦️.ts`.

use semio_framework_canvas_camera::camera;

/// 🌊️ Points a stroke buffers before it streams the buffer as one history-neutral segment.
pub const STROKE_POINT_CAP: usize = 2048;
/// ⚠️ The count from which the user is told the stroke is nearing the segment boundary.
pub const STROKE_WARNING_POINTS: usize = STROKE_POINT_CAP * 9 / 10;
const ZOOM_FACTOR: f64 = 1.25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelCursor {
    pub x: u32,
    pub y: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelExtent {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelMarquee {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeLimit {
    Ok,
    Warn,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrokeRollover {
    pub batch: Vec<[f64; 2]>,
    pub points: Vec<[f64; 2]>,
    pub sent: usize,
}

fn arrow(key: &str) -> Option<(i64, i64)> {
    match key {
        "ArrowLeft" => Some((-1, 0)),
        "ArrowRight" => Some((1, 0)),
        "ArrowUp" => Some((0, -1)),
        "ArrowDown" => Some((0, 1)),
        _ => None,
    }
}

/// 🧭️ Moves the cursor by `stride` pixels along an arrow key and clamps it to the image; other keys answer `None`.
pub fn step_keyboard_cursor(cursor: PixelCursor, key: &str, extent: PixelExtent, stride: u32) -> Option<PixelCursor> {
    let (dx, dy) = arrow(key)?;
    let clamp = |value: i64, size: u32| value.clamp(0, i64::from(size.max(1)) - 1) as u32;
    let stride = i64::from(stride);
    Some(PixelCursor { x: clamp(i64::from(cursor.x) + dx * stride, extent.width), y: clamp(i64::from(cursor.y) + dy * stride, extent.height) })
}

/// 🖋️ A stamp is a two-point stroke through the pixel center, the exact payload shape a pointer click produces.
pub fn keyboard_stamp_path(cursor: PixelCursor) -> [[f64; 2]; 2] {
    let point = [f64::from(cursor.x) + 0.5, f64::from(cursor.y) + 0.5];
    [point, point]
}

/// ▭ The inclusive rectangle spanned by the anchor pixel and the cursor pixel.
pub fn keyboard_marquee(anchor: PixelCursor, cursor: PixelCursor) -> PixelMarquee {
    PixelMarquee { x: anchor.x.min(cursor.x), y: anchor.y.min(cursor.y), width: anchor.x.abs_diff(cursor.x) + 1, height: anchor.y.abs_diff(cursor.y) + 1 }
}

/// 📣️ The live-region text for the cursor, one-based and localized (`de`, otherwise English).
pub fn cursor_announcement(locale: &str, cursor: PixelCursor, extent: PixelExtent) -> String {
    let (column, row) = (cursor.x + 1, cursor.y + 1);
    if locale == "de" {
        format!("Pixel Spalte {column} von {}, Zeile {row} von {}", extent.width, extent.height)
    } else {
        format!("Pixel column {column} of {}, row {row} of {}", extent.width, extent.height)
    }
}

/// 📍️ The live-region text for the clone and heal source set at `cursor`, or with `None` the hint that none is set yet.
pub fn source_announcement(locale: &str, cursor: Option<PixelCursor>) -> String {
    match (cursor, locale == "de") {
        (Some(cursor), true) => format!("Quellpunkt bei Spalte {}, Zeile {}", cursor.x + 1, cursor.y + 1),
        (Some(cursor), false) => format!("Source point at column {}, row {}", cursor.x + 1, cursor.y + 1),
        (None, true) => "Zuerst einen Quellpunkt setzen: Alt+Eingabe oder Alt-Klick".into(),
        (None, false) => "Set a source point first: Alt+Enter or Alt-click".into(),
    }
}

/// 🌈️ The live-region text once the keyboard fixed a gradient's start at `cursor`.
pub fn gradient_announcement(locale: &str, cursor: PixelCursor) -> String {
    if locale == "de" {
        format!("Verlaufsanfang bei Spalte {}, Zeile {}; Ende wählen und Eingabe drücken", cursor.x + 1, cursor.y + 1)
    } else {
        format!("Gradient starts at column {}, row {}; choose the end and press Enter", cursor.x + 1, cursor.y + 1)
    }
}

/// 🔍️ Zoom (`+`, `=`, `-`), reset (`0`) and pan (arrows, `screen_stride` screen pixels) when no tool owns the arrows.
pub fn keyboard_camera_step(camera: [f64; 3], key: &str, screen_stride: f64) -> Option<[f64; 3]> {
    let zoom = camera::clamp_zoom;
    let [x, y, z] = camera;
    match key {
        "+" | "=" => Some([x, y, zoom(z * ZOOM_FACTOR)]),
        "-" => Some([x, y, zoom(z / ZOOM_FACTOR)]),
        "0" => Some([x, y, 1.0]),
        _ => arrow(key).map(|(dx, dy)| [x + dx as f64 * screen_stride / z, y + dy as f64 * screen_stride / z, z]),
    }
}

/// 🚦️ How close a buffered stroke is to its segment boundary.
pub fn stroke_limit_state(count: usize) -> StrokeLimit {
    if count >= STROKE_POINT_CAP {
        StrokeLimit::Full
    } else if count >= STROKE_WARNING_POINTS {
        StrokeLimit::Warn
    } else {
        StrokeLimit::Ok
    }
}

/// ✂️ At the cap, hands out the unsent points as one stream batch and restarts the buffer at the last point so the gesture stays one history step.
pub fn rollover_stroke(points: &[[f64; 2]], sent: usize, cap: usize) -> Option<StrokeRollover> {
    (points.len() >= cap).then(|| StrokeRollover { batch: points[sent.min(points.len())..].to_vec(), points: points.last().copied().into_iter().collect(), sent: 1 })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelKeyTool {
    Layers,
    Brush,
    Pencil,
    Eraser,
    Gradient,
    /// 📍️ Clone and heal, which read from a source point.
    Sampled(&'static str),
    /// 🖌️ Smudge, dodge and burn.
    Retouch(&'static str),
    Bucket,
    MagicEraser,
    SampleColor,
    Wand,
    Rectangle,
    Ellipse,
    Lasso,
}

impl PixelKeyTool {
    /// 🧰️ The tool a raster utility id puts the keyboard in, `Layers` for every utility that owns no pixel tool.
    pub fn from_utility(utility: &str) -> Self {
        match utility {
            "paintBrush" => Self::Brush,
            "paintPencil" => Self::Pencil,
            "paintGradient" => Self::Gradient,
            "retouchClone" => Self::Sampled("clone"),
            "retouchHeal" => Self::Sampled("heal"),
            "retouchSmudge" => Self::Retouch("smudge"),
            "retouchDodge" => Self::Retouch("dodge"),
            "retouchBurn" => Self::Retouch("burn"),
            "paintEraser" => Self::Eraser,
            "paintBucket" => Self::Bucket,
            "paintMagicEraser" => Self::MagicEraser,
            "sampleColor" => Self::SampleColor,
            "selectWand" => Self::Wand,
            "selectMarquee" => Self::Rectangle,
            "selectEllipse" => Self::Ellipse,
            "selectLasso" => Self::Lasso,
            _ => Self::Layers,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PixelKeyInput<'a> {
    pub key: &'a str,
    pub space: bool,
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub repeat: bool,
    /// 📏️ The press is the straight-line chord in force.
    pub line: bool,
}

/// 🎹️ What one key press asks of the caller: nothing, a camera to publish, a published edit already queued on the host, or a pixel selection to compute.
#[derive(Clone, Debug, PartialEq)]
pub enum PixelKeyOutcome {
    Ignored,
    Consumed,
    Camera([f64; 3]),
    Edit,
    Sample([u8; 4]),
    SampleMask(u8),
    Select { method: &'static str, path: Vec<[f64; 2]> },
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🎹️pixel-keys/🦀️.rs"]
mod tests;
