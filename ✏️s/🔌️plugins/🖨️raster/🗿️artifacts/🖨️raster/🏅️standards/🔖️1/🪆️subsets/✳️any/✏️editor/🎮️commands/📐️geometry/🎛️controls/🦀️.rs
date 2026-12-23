//! 🎛️ The numeric form of a free transform as a command carries it, and the matrices it composes to.

use semio_framework_pixels_resample::{compose, Filter, Matrix, TransformControls};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_model::RasterTransform;

fn one() -> f64 {
    1.0
}

/// 🎚️ Scale and flip, then skew, then rotation about the pivot, then a move.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct RasterTransformControls {
    #[value(default)]
    pub pivot_x: f64,
    #[value(default)]
    pub pivot_y: f64,
    #[value(default)]
    pub translate_x: f64,
    #[value(default)]
    pub translate_y: f64,
    #[value(default = "one")]
    pub scale_x: f64,
    #[value(default = "one")]
    pub scale_y: f64,
    #[value(default)]
    pub rotation_degrees: f64,
    #[value(default)]
    pub skew_x_degrees: f64,
    #[value(default)]
    pub skew_y_degrees: f64,
    #[value(default)]
    pub flip_horizontal: bool,
    #[value(default)]
    pub flip_vertical: bool,
    #[value(default)]
    pub constrain_proportions: bool,
}

impl Default for RasterTransformControls {
    fn default() -> Self {
        Self { pivot_x: 0.0, pivot_y: 0.0, translate_x: 0.0, translate_y: 0.0, scale_x: one(), scale_y: one(), rotation_degrees: 0.0, skew_x_degrees: 0.0, skew_y_degrees: 0.0, flip_horizontal: false, flip_vertical: false, constrain_proportions: false }
    }
}

impl RasterTransformControls {
    /// ➗️ The source to destination matrix, or the fault code of controls outside their range.
    pub fn matrix(&self) -> Result<Matrix, &'static str> {
        compose(&TransformControls {
            pivot_x: self.pivot_x,
            pivot_y: self.pivot_y,
            translate_x: self.translate_x,
            translate_y: self.translate_y,
            scale_x: self.scale_x,
            scale_y: self.scale_y,
            rotation_degrees: self.rotation_degrees,
            skew_x_degrees: self.skew_x_degrees,
            skew_y_degrees: self.skew_y_degrees,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            constrain_proportions: self.constrain_proportions,
        })
        .map_err(|_| "raster.transform.invalid")
    }
}

/// 🟰️ Whether `matrix` moves nothing.
pub fn identity(matrix: Matrix) -> bool {
    matrix == [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
}

/// 🧭️ The layer's placement with `matrix`, stated in parent coordinates, applied on top of it.
pub fn placed(matrix: Matrix, layer: &RasterTransform) -> RasterTransform {
    let [a, b, c, d, e, f] = matrix;
    RasterTransform {
        a: a * layer.a + c * layer.b,
        b: b * layer.a + d * layer.b,
        c: a * layer.c + c * layer.d,
        d: b * layer.c + d * layer.d,
        x: a * layer.x + c * layer.y + e,
        y: b * layer.x + d * layer.y + f,
    }
}

/// 🔤️ The wire names of the resampling filters.
pub const RASTER_RESAMPLE_FILTERS: [&str; 4] = ["nearest", "bilinear", "bicubic", "lanczos"];

/// 🔎️ The filter `name` means.
pub fn filter(name: &str) -> Result<Filter, &'static str> {
    match name {
        "nearest" => Ok(Filter::Nearest),
        "bilinear" => Ok(Filter::Bilinear),
        "bicubic" => Ok(Filter::Bicubic),
        "lanczos" => Ok(Filter::Lanczos3),
        _ => Err("raster.transform.invalid"),
    }
}
