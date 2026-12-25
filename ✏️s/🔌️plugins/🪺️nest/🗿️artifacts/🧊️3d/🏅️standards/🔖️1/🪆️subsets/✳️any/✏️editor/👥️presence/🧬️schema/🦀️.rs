//! 🧬️ presence schema of `s.nest.nest3d`, mirroring `Nest3dPresence`.

/// 🧬️ presence facet of `s.nest.nest3d`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Nest3dPresence {
    pub selection: Vec<String>,
    pub held: Vec<String>,
    pub hovered: String,
    pub cursor: Vec<f64>,
}
