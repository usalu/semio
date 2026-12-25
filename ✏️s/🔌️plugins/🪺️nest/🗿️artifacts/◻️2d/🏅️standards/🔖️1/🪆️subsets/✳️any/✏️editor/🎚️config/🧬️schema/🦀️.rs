//! 🧬️ config schema of `s.nest.nest2d`, mirroring `Nest2dConfig`.

/// 🧬️ config facet of `s.nest.nest2d`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Nest2dConfig {
    pub camera_x: f64,
    pub camera_y: f64,
    pub camera_zoom: f64,
    pub pin_on_drop: bool,
    pub snapping: bool,
    pub show_labels: bool,
    pub active_tool: String,
}
