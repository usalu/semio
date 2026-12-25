//! 🧮️ and combinations — the records every fem3d facet (snapshot, diff, mutations, io, editor) names.
//! 🏗️ FEM 3D structural model entities: nodes, members, solids, materials, sections, supports, loads, load cases

pub use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
pub use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{decode_fixed_dofs,decode_fixed_dofs_controlled,retire_fixed_dofs};
pub use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAdaptiveSettings, FemElementOrder, FemPreconditioner, FemSingularityMode, FemSingularitySettings, FemSolver};
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use std::collections::BTreeMap;

pub const FEM_3D_SCHEMA: &str = "fem.3d";



/// 🔩️ A two-node member: an axial `Bar` or a full 6-DOF `Frame` with a local-axis `roll` angle (radians).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[repr(u8)]
pub enum FemElement {
    #[value(rename_all = "camelCase")]
    Bar { id: String, start: String, end: String, material_id: String, section_id: String },
    #[value(rename_all = "camelCase")]
    Frame { id: String, start: String, end: String, material_id: String, section_id: String, roll: f64 },
}

/// 🪪️ A `FemElement`'s stable id, across its `Bar`/`Frame` variants.
pub fn element_id(element: &FemElement) -> &str {
    match element {
        FemElement::Bar { id, .. } | FemElement::Frame { id, .. } => id,
    }
}



/// 📐️ Cross-section properties: area (m²), second moments of area about local y/z (m⁴), torsion constant (m⁴).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "section")]
pub struct FemSection {
    pub id: String,
    pub name: String,
    pub area: f64,
    pub iy: f64,
    pub iz: f64,
    pub j: f64,
}

/// 🌀️ Grounded spring stiffnesses of a support: N/m and N·m/rad at a node, N/m per m² on a face.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct FemSupportSpring {
    pub tx: f64,
    pub ty: f64,
    pub tz: f64,
    pub rx: f64,
    pub ry: f64,
    pub rz: f64,
}

impl FemSupportSpring {
    /// 🫙️ `true` when no DOF is sprung, the form the wire omits.
    pub fn is_zero(&self) -> bool {
        self.stiffnesses().iter().all(|(_, _, stiffness)| *stiffness == 0.0)
    }

    /// 🗂️ `(suffix, dof, stiffness)` in canonical DOF order; the suffix names the grounded spring `{support}_k{suffix}`.
    pub fn stiffnesses(&self) -> [(&'static str, FemDof, f64); 6] {
        [("tx", FemDof::Tx, self.tx), ("ty", FemDof::Ty, self.ty), ("tz", FemDof::Tz, self.tz), ("rx", FemDof::Rx, self.rx), ("ry", FemDof::Ry, self.ry), ("rz", FemDof::Rz, self.rz)]
    }
}

/// 🧱️ The face of a solid a support is spread over: `0` the base, `1` the top, `2 + i` the side wall over footprint edge `i`. Empty for a point support.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct FemSupportFace {
    pub solid_id: String,
    pub index: usize,
}

impl FemSupportFace {
    /// 🫙️ `true` for a point support.
    pub fn is_none(&self) -> bool {
        self.solid_id.is_empty() && self.index == 0
    }
}

/// 🔒️ A support of one node, or of every mesh node on one face of a solid: the DOFs held at zero (or at a `FemLoad::Prescribed` value) and the DOFs grounded through springs.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "support")]
pub struct FemSupport {
    pub id: String,
    pub node_id: String,
    #[value(deserialize_with="self::decode_fixed_dofs",deserialize_controlled_with="self::decode_fixed_dofs_controlled",retire_with="self::retire_fixed_dofs")]
    pub fixed: Vec<FemDof>,
    #[value(default, skip_serializing_if = "FemSupportSpring::is_zero")]
    pub spring: FemSupportSpring,
    #[value(default, skip_serializing_if = "FemSupportFace::is_none")]
    pub face: FemSupportFace,
}

impl FemSupport {
    /// 🚫️ Why this support is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        let springs = self.spring.stiffnesses();
        let on_face = !self.face.is_none();
        let rotation = |dof: FemDof| matches!(dof, FemDof::Rx | FemDof::Ry | FemDof::Rz);
        let reason = if on_face && self.face.solid_id.is_empty() {
            "a face support names a solid"
        } else if on_face && !self.node_id.is_empty() {
            "a face support names a solid and no node"
        } else if !on_face && self.node_id.is_empty() {
            "a support needs a node or a solid face"
        } else if springs.iter().any(|(_, _, stiffness)| !(stiffness.is_finite() && *stiffness >= 0.0)) {
            "a spring stiffness must be finite and not negative"
        } else if on_face && (self.fixed.iter().any(|dof| rotation(*dof)) || springs.iter().any(|(_, dof, stiffness)| rotation(*dof) && *stiffness > 0.0)) {
            "a face support holds only tx, ty and tz"
        } else if springs.iter().any(|(_, dof, stiffness)| *stiffness > 0.0 && self.fixed.contains(dof)) {
            "a dof is either fixed or elastic"
        } else {
            return None;
        };
        Some(reason.to_string())
    }
}

/// 🏋️ A load of one load case, SI units in global axes: a nodal force or moment, a member line load (N/m), a normal pressure (Pa) over a solid's upward surface, a traction (Pa) on one face of a solid, a force (N) at a point inside a solid, a temperature change (K) of a solid or member, or a prescribed displacement (m, rad) of a restrained DOF.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[repr(u8)]
pub enum FemLoad {
    #[value(rename_all = "camelCase")]
    Nodal { id: String, node_id: String, dof: FemDof, value: f64 },
    #[value(rename_all = "camelCase")]
    MemberUdl { id: String, element_id: String, wx: f64, wy: f64, wz: f64 },
    #[value(rename_all = "camelCase")]
    Area { id: String, solid_id: String, pressure: f64 },
    #[value(rename_all = "camelCase")]
    Face { id: String, solid_id: String, face: usize, fx: f64, fy: f64, fz: f64 },
    #[value(rename_all = "camelCase")]
    Point { id: String, solid_id: String, x: f64, y: f64, z: f64, fx: f64, fy: f64, fz: f64 },
    #[value(rename_all = "camelCase")]
    Thermal { id: String, solid_id: String, delta_t: f64 },
    #[value(rename_all = "camelCase")]
    MemberThermal { id: String, element_id: String, delta_t: f64 },
    #[value(rename_all = "camelCase")]
    Prescribed { id: String, node_id: String, dof: FemDof, value: f64 },
}

impl FemLoad {
    /// 🚫️ Why this load is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        let finite = |values: &[f64]| values.iter().all(|value| value.is_finite());
        let admissible = match self {
            FemLoad::Nodal { value, .. } | FemLoad::Prescribed { value, .. } => value.is_finite(),
            FemLoad::MemberUdl { wx, wy, wz, .. } => finite(&[*wx, *wy, *wz]),
            FemLoad::Area { pressure, .. } => pressure.is_finite(),
            FemLoad::Face { fx, fy, fz, .. } => finite(&[*fx, *fy, *fz]),
            FemLoad::Point { x, y, z, fx, fy, fz, .. } => finite(&[*x, *y, *z, *fx, *fy, *fz]),
            FemLoad::Thermal { delta_t, .. } | FemLoad::MemberThermal { delta_t, .. } => {
                return (!(delta_t.is_finite() && *delta_t > -273.15)).then(|| "a temperature change must be finite and above -273.15 K".to_string());
            }
        };
        (!admissible).then(|| "every value of a load must be finite".to_string())
    }
}

/// 🪪️ A `FemLoad`'s stable id, across every variant.
pub fn load_id(load: &FemLoad) -> &str {
    match load {
        FemLoad::Nodal { id, .. }
        | FemLoad::MemberUdl { id, .. }
        | FemLoad::Area { id, .. }
        | FemLoad::Face { id, .. }
        | FemLoad::Point { id, .. }
        | FemLoad::Thermal { id, .. }
        | FemLoad::MemberThermal { id, .. }
        | FemLoad::Prescribed { id, .. } => id,
    }
}

impl protocol::list_delta::Keyed for FemElement {
    type Key = String;
    fn key(&self) -> String {
        element_id(self).to_string()
    }
}

impl protocol::list_delta::Keyed for FemLoad {
    type Key = String;
    fn key(&self) -> String {
        load_id(self).to_string()
    }
}

macro_rules! keyed_by_id {
    ($($row:ty),*) => {$(
        impl protocol::list_delta::Keyed for $row {
            type Key = String;
            fn key(&self) -> String {
                self.id.clone()
            }
        }
    )*};
}
keyed_by_id!(FemSection, FemSolid, FemSupport, FemLoadCase, FemCombination);

/// 📦️ A named set of loads applied together for one analysis run, optionally including self-weight.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "loadcase")]
pub struct FemLoadCase {
    pub id: String,
    pub name: String,
    #[dsl(statements, block)]
    pub loads: Vec<FemLoad>,
    pub self_weight: bool,
}

/// 📦️ A linear combination of load cases — case id → factor terms superposed from already-solved
/// case results. `BTreeMap` (not `Vec<(String, f64)>`, which the DSL engine has no primitive for)
/// keyed by case id — duplicates collapse to the last value, which never happened in practice anyway.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "combination")]
pub struct FemCombination {
    pub id: String,
    pub name: String,
    pub terms: BTreeMap<String, f64>,
}


/// 🧭️ The world axis a `FemSolid`'s footprint is extruded along. The footprint plane is the one
/// perpendicular to it and its `(u, v)` coordinates are the two remaining world axes in world order —
/// `X`: `(y, z)`, `Y`: `(x, z)`, `Z`: `(x, y)` — so a wall drawn in elevation (`Y`, footprint `(x, z)`
/// with window holes, extruded through its thickness) and a gable roof (`Y`, a chevron section
/// extruded along the ridge) are the same record a floor slab is (`Z`, footprint `(x, y)` extruded
/// upward). `base_z` is the offset along this axis, `height` the extrusion length.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub enum FemAxis {
    #[dsl(key = "x")]
    X,
    #[dsl(key = "y")]
    Y,
    #[default]
    #[dsl(key = "z")]
    Z,
}

/// 🌉️ Hand-written like `FemDof`'s: a plain unit-only string enum whose wire shape is the bare key.
impl semio_framework_value::ToValue for FemAxis {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::String(self.key().to_string())
    }
}
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for FemAxis {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::String(self.key()))
    }
}

impl semio_framework_value::FromValue for FemAxis {
    fn from_value_controlled(value:&semio_framework_value::DslValue,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{
        control.checkpoint()?;
        match value.as_str(){Some("x")=>Ok(Self::X),Some("y")=>Ok(Self::Y),Some("z")=>Ok(Self::Z),_=>Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"expected a canonical extrusion axis key"))}
    }
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_value::DslValue::String(text) => match text.as_str(){"x"=>Ok(Self::X),"y"=>Ok(Self::Y),"z"=>Ok(Self::Z),_=>Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"expected a canonical extrusion axis key"))},
            other => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

impl FemAxis {
    pub const ALL: [FemAxis; 3] = [FemAxis::X, FemAxis::Y, FemAxis::Z];

    /// 🔤️ The wire key (`x`/`y`/`z`).
    pub fn key(self) -> &'static str {
        match self {
            FemAxis::X => "x",
            FemAxis::Y => "y",
            FemAxis::Z => "z",
        }
    }

    /// 🔤️ Parses the wire key, case-insensitively.
    pub fn from_key(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "x" => Some(FemAxis::X),
            "y" => Some(FemAxis::Y),
            "z" => Some(FemAxis::Z),
            _ => None,
        }
    }

    /// 🌐️ Lifts a footprint point `(u, v)` at extrusion offset `w` into world `(x, y, z)`.
    pub fn to_world(self, u: f64, v: f64, w: f64) -> [f64; 3] {
        match self {
            FemAxis::X => [w, u, v],
            FemAxis::Y => [u, w, v],
            FemAxis::Z => [u, v, w],
        }
    }

    /// 🌐️ Projects a world point onto the footprint plane: `(u, v)` and the extrusion offset `w`.
    pub fn from_world(self, point: [f64; 3]) -> ([f64; 2], f64) {
        match self {
            FemAxis::X => ([point[1], point[2]], point[0]),
            FemAxis::Y => ([point[0], point[2]], point[1]),
            FemAxis::Z => ([point[0], point[1]], point[2]),
        }
    }

    /// 🧭️ The unit extrusion direction in world space.
    pub fn direction(self) -> [f64; 3] {
        self.to_world(0.0, 0.0, 1.0)
    }
}

/// 🧱️ A meshed continuum solid — a polygon footprint (with optional holes) extruded along `axis` from
/// offset `base_z` by `height` across `layers` equal-height layers, filled with `Tet4` elements at
/// solve time (see `semio_s_artifact_fem_3d_engine::fem3d_engine::meshing::resolve_geometry`) — mirrors `fem_2d::FemRegion`,
/// extended into 3D via `semio_s_fem_mesh_derived`'s extrusion + tet-splitting. Footprint coordinates are
/// the world axes `FemAxis` names for the extrusion axis.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "solid")]
pub struct FemSolid {
    pub id: String,
    pub name: String,
    pub outline: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
    pub base_z: f64,
    pub height: f64,
    pub layers: usize,
    pub mesh_size: f64,
    pub material_id: String,
    pub axis: FemAxis,
}

impl FemSolid {
    /// 🔢️ Edges of the outline and of every hole, the side walls of the extrusion.
    pub fn footprint_edge_count(&self) -> usize {
        self.outline.len() + self.holes.iter().map(Vec::len).sum::<usize>()
    }
}

#[cfg(test)]
#[test]
fn extrusion_axis_native_projection_matches_pack_value_schema() {
    use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonTree};
    let schema: serde_json::Value = serde_json::from_str(include_str!("../📸️snapshot/🔣️.json")).expect("the authored FEM 3D schema");
    let expected = schema["$defs"]["FemSolid"]["properties"]["axis"]["enum"].as_array().expect("the authored axis keys");
    let axes = [FemAxis::X, FemAxis::Y, FemAxis::Z];
    assert_eq!(expected.len(), axes.len());
    for (axis, key) in axes.into_iter().zip(expected) {
        let key = key.as_str().expect("an axis string");
        assert_eq!(semio_framework_value::ToValue::to_value(&axis), semio_framework_value::DslValue::String(key.to_owned()));
        let ArtifactCanonicalJsonNode::String(projected) = axis.canonical_tree_node().expect("an axis projection") else {
            panic!("an axis projects its authored key");
        };
        assert_eq!(projected, key);
    }
}

/// 🎯️ Where a local mesh size applies: a node, a member, the footprint of a solid or a point.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
#[repr(u8)]
pub enum FemMeshTarget {
    Node { id: String },
    Element { id: String },
    Solid { id: String },
    Point { at: [f64; 3] },
}

impl FemMeshTarget {
    /// 🚫️ Why this target is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        match self {
            FemMeshTarget::Node { id } | FemMeshTarget::Element { id } | FemMeshTarget::Solid { id } => id.is_empty().then(|| "a mesh size target names an entity".to_string()),
            FemMeshTarget::Point { at } => (!at.iter().all(|value| value.is_finite())).then(|| "a mesh size point must be finite".to_string()),
        }
    }
}

/// 📏️ One local element size (m), graded out over `radius` (m) when given.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "size")]
pub struct FemMeshSize {
    pub id: String,
    #[dsl(statements, block)]
    pub target: Box<FemMeshTarget>,
    pub size: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
}

impl FemMeshSize {
    /// 🚫️ Why this local size is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if self.id.is_empty() {
            Some("a mesh size needs an id".to_string())
        } else if !positive(self.size) || self.radius.is_some_and(|radius| !positive(radius)) {
            Some("a mesh size and its radius must be finite and positive".to_string())
        } else {
            self.target.violation()
        }
    }
}

/// 🕸️ The meshing controls of a document; an absent record means every default.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[dsl(keyword = "mesh")]
pub struct FemMeshSettings {
    pub order: FemElementOrder,
    #[value(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    pub min_size: f64,
    pub max_size: f64,
    pub growth_rate: f64,
    pub min_angle: f64,
    pub max_elements: usize,
    pub smoothing_iterations: u32,
    #[dsl(block)]
    pub singularities: FemSingularitySettings,
    #[dsl(block)]
    pub adaptive: FemAdaptiveSettings,
    pub sizes: Vec<FemMeshSize>,
}

impl Default for FemMeshSettings {
    fn default() -> Self {
        Self { order: FemElementOrder::Linear, size: None, min_size: 0.001, max_size: 10.0, growth_rate: 1.3, min_angle: 25.0, max_elements: 50_000, smoothing_iterations: 3, singularities: FemSingularitySettings::default(), adaptive: FemAdaptiveSettings::default(), sizes: Vec::new() }
    }
}

impl FemMeshSettings {
    /// 🚫️ The first range these controls break, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let FemSingularitySettings { corner_angle, size_ratio, radius, .. } = self.singularities;
        let FemAdaptiveSettings { target_error, max_iterations, singular_reach, pass_growth, .. } = self.adaptive;
        let reason = if self.size.is_some_and(|size| !positive(size)) {
            "the mesh size must be finite and positive"
        } else if !(positive(self.min_size) && positive(self.max_size) && self.min_size <= self.max_size) {
            "the mesh size bounds must be positive and ordered"
        } else if !(self.growth_rate.is_finite() && self.growth_rate >= 1.0) {
            "the growth rate must be at least 1"
        } else if !(0.0..=33.0).contains(&self.min_angle) {
            "the minimum angle must lie in 0 to 33 degrees"
        } else if self.max_elements == 0 || u32::try_from(self.max_elements).is_err() {
            "the element budget must be a positive unsigned 32-bit number"
        } else if self.smoothing_iterations > 20 {
            "at most 20 smoothing iterations are allowed"
        } else if !(corner_angle > 180.0 && corner_angle < 360.0) {
            "the corner angle must lie between 180 and 360 degrees"
        } else if !(size_ratio > 0.0 && size_ratio <= 1.0) {
            "the singular size ratio must lie in (0, 1]"
        } else if radius.is_some_and(|radius| !positive(radius)) {
            "the singularity radius must be finite and positive"
        } else if !(target_error > 0.0 && target_error < 100.0) {
            "the target error must lie between 0 and 100 percent"
        } else if !(1..=10).contains(&max_iterations) {
            "adaptive refinement takes 1 to 10 passes"
        } else if !(singular_reach.is_finite() && singular_reach >= 0.0) {
            "the singular reach must be finite and not negative"
        } else if !(pass_growth.is_finite() && pass_growth > 1.0) {
            "the pass growth must exceed 1"
        } else if let Some(reason) = self.sizes.iter().find_map(FemMeshSize::violation) {
            return Some(reason);
        } else if self.sizes.iter().enumerate().any(|(index, row)| self.sizes[..index].iter().any(|other| other.id == row.id)) {
            "mesh size ids must be unique"
        } else {
            return None;
        };
        Some(reason.to_string())
    }
}

pub use semio_s_fem_node::volumetric::FemNode;

pub use semio_s_fem_node::volumetric::FemNodeValue;

pub use semio_s_fem_material::volumetric::FemMaterial;

pub use semio_s_fem_material::volumetric::FemMaterialValue;

