//! 🖼️ The view and gesture settings owned by one UV window.

#[derive(Clone, Debug, PartialEq)]
pub struct UvSettings {
    pub checker: bool,
    pub stretch: bool,
    pub pixel_snap: bool,
    pub select_island: bool,
    pub scale_axes: bool,
    pub move_u: f64,
    pub move_v: f64,
    pub angle: f64,
    pub scale_u: f64,
    pub scale_v: f64,
    pub model_source: String,
}

impl Default for UvSettings {
    fn default() -> Self {
        Self { checker: false, stretch: false, pixel_snap: false, select_island: false, scale_axes: false, move_u: 0.0, move_v: 0.0, angle: 0.0, scale_u: 1.0, scale_v: 1.0, model_source: String::new() }
    }
}
