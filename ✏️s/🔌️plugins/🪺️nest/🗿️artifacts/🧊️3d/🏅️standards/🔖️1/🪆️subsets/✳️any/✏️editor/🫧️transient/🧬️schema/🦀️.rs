//! 🧬️ transient schema of `s.nest.nest3d`, mirroring `Nest3dTransient`.

/// 🧬️ transient facet of `s.nest.nest3d`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Nest3dTransient {
    pub held: Vec<String>,
    pub measure: Vec<f64>,
    pub waiting_page: u32,
}
