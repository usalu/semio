//! 🧬️ transient schema of `s.nest.nest2d`, mirroring `Nest2dTransient`.

/// 🧬️ transient facet of `s.nest.nest2d`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Nest2dTransient {
    pub drag_keys: Vec<String>,
    pub drag_linear_base: Vec<String>,
    pub drag_linear_distances: Vec<f64>,
    pub drag_from: Vec<f64>,
    pub drag_to: Vec<f64>,
    pub measure: Vec<f64>,
    pub turn: Vec<f64>,
    pub drop: Vec<f64>,
    pub projection_stock: Vec<String>,
    pub projection_copy: Vec<u32>,
    pub projection_fit: Vec<f64>,
    pub projection_offsets: Vec<f64>,
}
