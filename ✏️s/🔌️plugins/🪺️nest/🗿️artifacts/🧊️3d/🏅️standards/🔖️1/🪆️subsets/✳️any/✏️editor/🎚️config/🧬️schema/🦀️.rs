//! 🧬️ config schema of `s.nest.nest3d`, mirroring `Nest3dConfig`.

/// 🧬️ config facet of `s.nest.nest3d`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Nest3dConfig {
    pub orbit_target_x: f64,
    pub orbit_target_y: f64,
    pub orbit_target_z: f64,
    pub orbit_yaw: f64,
    pub orbit_pitch: f64,
    pub orbit_distance: f64,
    pub pin_on_drop: bool,
    pub snapping: bool,
    pub show_labels: bool,
    pub active_tool: String,
    pub section_axis: String,
    pub section_fraction: f64,
    pub load_step: u64,
    pub target_reveal: String,
}
