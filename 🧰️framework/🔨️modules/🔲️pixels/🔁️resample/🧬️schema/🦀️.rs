//! 🧬️ The schema of resize, free transform and canvas placement: filters, rectangles, controls, limits and refusals (`🔣️.json`).

/// ↔️ The longest image or window side.
pub const MAXIMUM_SIDE: u32 = 16_384;
/// 🔢️ The most pixels of one image or window.
pub const MAXIMUM_PIXELS: u64 = 67_108_864;
/// 🔬️ The strongest reduction one resize applies to a side.
pub const MAXIMUM_RESIZE_REDUCTION: u32 = 64;
/// 👣️ The widest a free transform stretches its filter; stronger reductions alias and go through a resize first.
pub const MAXIMUM_TRANSFORM_FOOTPRINT: f64 = 16.0;

/// ➗️ A source to destination affine map `[a, b, c, d, e, f]`: `x' = a x + c y + e`, `y' = b x + d y + f`.
pub type Matrix = [f64; 6];

/// 🎚️ The reconstruction filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Bilinear,
    Bicubic,
    Lanczos3,
}

/// 🧱️ What one source pixel is: four RGBA bytes, or one selection coverage byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleKind {
    Pixels,
    Mask,
}

/// ⚓️ The part of the old canvas that keeps its place when the canvas size changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

/// 🔲️ A rectangle of pixels; a destination window of a transform may start at negative coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// 🎛️ The numeric form of a free transform: scale and flip, then skew, then rotation about the pivot, then a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformControls {
    pub pivot_x: f64,
    pub pivot_y: f64,
    pub translate_x: f64,
    pub translate_y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotation_degrees: f64,
    pub skew_x_degrees: f64,
    pub skew_y_degrees: f64,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub constrain_proportions: bool,
}

/// 📊️ Work units done and in total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
}

/// ⛔️ Why pixels cannot be resampled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResampleError {
    /// 📐️ A side, pixel count or reduction is outside the limits.
    Extent,
    /// ➗️ A transform is not finite, out of range or not invertible.
    Matrix,
    /// 🔲️ A window is empty or leaves the destination.
    Window,
    /// 🧮️ A caller buffer has the wrong length.
    Samples,
    /// 🛑️ The job was cancelled.
    Cancelled,
}
