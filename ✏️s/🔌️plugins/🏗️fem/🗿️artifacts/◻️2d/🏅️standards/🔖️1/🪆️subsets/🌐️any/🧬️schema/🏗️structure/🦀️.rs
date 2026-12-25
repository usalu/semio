//! 🗃️ combinations and analysis settings — the records every fem2d facet (snapshot, diff, mutations, io, editor) names.
//! 🏗️ FEM 2D structural model entities: nodes, members, materials, sections, supports, loads, load cases, regions,

use semio_framework_value::DslValue;

use semio_framework_value::FromValue;

use semio_framework_value::ToValue;

use semio_framework_value::ValueError;
use semio_s_fem_model::Dof;

pub const FEM_2D_SCHEMA: &str = "fem.2d";

/// 🔤️ A plain string enum whose wire shape is the bare key.
macro_rules! string_enum {
    ($name:ident { $($variant:ident => $key:literal),+ }) => {
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn key(self) -> &'static str {
                match self {
                    $($name::$variant => $key),+
                }
            }
            pub fn from_key(key: &str) -> Option<Self> {
                match key {
                    $($key => Some($name::$variant),)+
                    _ => None,
                }
            }
        }
        impl ToValue for $name {
            fn to_value(&self) -> DslValue {
                DslValue::String(self.key().to_string())
            }
            fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, ValueError> {
                control.copy_text(self.key()).map(DslValue::String)
            }
        }
        impl FromValue for $name {
            fn from_value(value: DslValue) -> Result<Self, ValueError> {
                value.as_str().and_then(Self::from_key).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, concat!("unknown ", stringify!($name), " key")))
            }
            fn from_value_controlled(value: &DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, ValueError> {
                control.checkpoint()?;
                Self::from_value(value.clone())
            }
        }
    };
}

/// 🔺️ Corner nodes only (Tri3, Tet4) or corner and midside nodes (Tri6, Tet10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FemElementOrder {
    #[default]
    #[dsl(key = "linear")]
    Linear,
    #[dsl(key = "quadratic")]
    Quadratic,
}
string_enum!(FemElementOrder { Linear => "linear", Quadratic => "quadratic" });

/// 🚨️ Ignore singularities, report them, or report and refine around them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FemSingularityMode {
    #[default]
    #[dsl(key = "refine")]
    Refine,
    #[dsl(key = "off")]
    Off,
    #[dsl(key = "detect")]
    Detect,
}
string_enum!(FemSingularityMode { Refine => "refine", Off => "off", Detect => "detect" });

/// 🔀️ The solver of the stiffness system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FemSolver {
    #[default]
    #[dsl(key = "direct")]
    Direct,
    #[dsl(key = "iterative")]
    Iterative,
}
string_enum!(FemSolver { Direct => "direct", Iterative => "iterative" });

/// 🧮️ The preconditioner of the iterative solver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FemPreconditioner {
    #[default]
    #[dsl(key = "ssor")]
    Ssor,
    #[dsl(key = "jacobi")]
    Jacobi,
}
string_enum!(FemPreconditioner { Ssor => "ssor", Jacobi => "jacobi" });

/// 🧱️ The plane idealisation of continuum regions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum FemFormulation {
    #[default]
    #[dsl(key = "planeStress")]
    PlaneStress,
    #[dsl(key = "planeStrain")]
    PlaneStrain,
}
string_enum!(FemFormulation { PlaneStress => "planeStress", PlaneStrain => "planeStrain" });


#[path = "🔏️physics-fingerprint/🦀️.rs"]
mod physics_fingerprint;
pub use physics_fingerprint::{rebinds_generation, AnalysisField, PhysicsHasher};



/// 🔒️ A DOF tag mirroring `semio_s_fem_model::Dof`'s 6 variants, kept locally: the DSL engine's `DslField`
/// binding can only be derived for a type/trait pair with a local half (orphan rule), and both
/// `Dof` and `DslField` are foreign to this crate. Converted at every `crate::core` boundary via `From`.
///
/// 🔗️ Canonical shared definition (11-type fem2d/fem3d dup consolidation, ticket
/// 26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM wave 4): `fem3d`'s `FemDof` used to be a byte-identical
/// second copy of this exact enum; it now re-exports this one (`crate::standards::v1::subsets::any::schema::structure::FemDof`)
/// instead — see `🗿️artifacts/🧊️3d/🦀️.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[repr(u8)]
pub enum FemDof {
    #[dsl(key = "Tx")]
    Tx,
    #[dsl(key = "Ty")]
    Ty,
    #[dsl(key = "Tz")]
    Tz,
    #[dsl(key = "Rx")]
    Rx,
    #[dsl(key = "Ry")]
    Ry,
    #[dsl(key = "Rz")]
    Rz,
}

/// 🌉️ Hand-written, not derived: `#[derive(ToValue, FromValue)]`'s enum path only supports
/// internally-tagged (`#[value(tag = "…")]`) representations, but `FemDof` is a plain unit-only
/// "string enum" — the value codec's untagged bare-string representation for an enum with no
/// `#[value(...)]` attribute at all — so the wire shape here is just the bare variant name.
impl FemDof {
    fn key(self) -> &'static str {
        match self {
            FemDof::Tx => "Tx",
            FemDof::Ty => "Ty",
            FemDof::Tz => "Tz",
            FemDof::Rx => "Rx",
            FemDof::Ry => "Ry",
            FemDof::Rz => "Rz",
        }
    }
}
impl ToValue for FemDof {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, ValueError> {
        control.copy_text(self.key()).map(DslValue::String)
    }
    fn to_value(&self) -> DslValue {
        DslValue::String(self.key().to_string())
    }
}
impl FromValue for FemDof {
    fn from_value_controlled(value:&DslValue,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,ValueError>{
        control.checkpoint()?;
        match value.as_str(){Some("Tx")=>Ok(Self::Tx),Some("Ty")=>Ok(Self::Ty),Some("Tz")=>Ok(Self::Tz),Some("Rx")=>Ok(Self::Rx),Some("Ry")=>Ok(Self::Ry),Some("Rz")=>Ok(Self::Rz),_=>Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"expected a canonical DOF key"))}
    }
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        match value {
            DslValue::String(s) => match s.as_str() {
                "Tx" => Ok(FemDof::Tx),
                "Ty" => Ok(FemDof::Ty),
                "Tz" => Ok(FemDof::Tz),
                "Rx" => Ok(FemDof::Rx),
                "Ry" => Ok(FemDof::Ry),
                "Rz" => Ok(FemDof::Rz),
                other => Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown FemDof variant `{other}`"))),
            },
            other => Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a string, found {other:?}"))),
        }
    }
}

impl FemDof {
    pub const ALL: [FemDof; 6] = [FemDof::Tx, FemDof::Ty, FemDof::Tz, FemDof::Rx, FemDof::Ry, FemDof::Rz];
    /// 📏️ Owned restraint sets use the unique canonical DOF order.
    pub fn canonical(values: &[Self]) -> bool { Self::ALL.into_iter().filter(|dof| values.contains(dof)).eq(values.iter().copied()) }
}

/// 🛂️ Checks at most six borrowed restraint keys before any decoded output exists.
fn validate_fixed_dofs(value:&DslValue,mut control:Option<&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>>)->Result<(),ValueError>{
    if let Some(control)=control.as_deref_mut(){control.checkpoint()?;}
    let values=value.as_array().ok_or_else(fixed_dof_refusal)?;
    if values.len()>FemDof::ALL.len(){return Err(fixed_dof_refusal());}
    let mut previous=0;
    for value in values{
        if let Some(control)=control.as_deref_mut(){control.checkpoint()?;}
        let rank=match value.as_str(){Some("Tx")=>1,Some("Ty")=>2,Some("Tz")=>3,Some("Rx")=>4,Some("Ry")=>5,Some("Rz")=>6,_=>return Err(fixed_dof_refusal())};
        if rank<=previous{return Err(fixed_dof_refusal());}previous=rank;
    }
    Ok(())
}

fn fixed_dof_refusal()->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"support restraints must be a unique canonical DOF set")}

/// 🔒️ Decodes a finite canonical restraint set at the cold document boundary.
pub fn decode_fixed_dofs(value:DslValue)->Result<Vec<FemDof>,ValueError>{
    validate_fixed_dofs(&value,None)?;
    Vec::<FemDof>::from_value(value)
}

/// 🎟️ Validates borrowed keys through the supplied control before funded vector decoding.
pub fn decode_fixed_dofs_controlled(value:&DslValue,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Vec<FemDof>,ValueError>{
    validate_fixed_dofs(value,Some(&mut *control))?;
    Vec::<FemDof>::from_value_controlled(value,control)
}

/// ♻️ Returns the finite decoded restraint scaffold through its typed codec owner.
pub fn retire_fixed_dofs(fixed:Vec<FemDof>){Vec::<FemDof>::retire_decoded(fixed);}

impl From<FemDof> for Dof {
    fn from(value: FemDof) -> Self {
        match value {
            FemDof::Tx => Dof::Tx,
            FemDof::Ty => Dof::Ty,
            FemDof::Tz => Dof::Tz,
            FemDof::Rx => Dof::Rx,
            FemDof::Ry => Dof::Ry,
            FemDof::Rz => Dof::Rz,
        }
    }
}

impl From<Dof> for FemDof {
    fn from(value: Dof) -> Self {
        match value {
            Dof::Tx => FemDof::Tx,
            Dof::Ty => FemDof::Ty,
            Dof::Tz => FemDof::Tz,
            Dof::Rx => FemDof::Rx,
            Dof::Ry => FemDof::Ry,
            Dof::Rz => FemDof::Rz,
        }
    }
}

/// 🔩️ A 2-node structural member — axial-only `Bar` or axial+bending `Beam`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[repr(u8)]
pub enum FemElement {
    #[value(rename_all = "camelCase")]
    Bar { id: String, start: String, end: String, material_id: String, section_id: String },
    #[value(rename_all = "camelCase")]
    Beam { id: String, start: String, end: String, material_id: String, section_id: String },
}

/// 🪪️ A `FemElement`'s stable id, across both variants.
pub fn element_id(element: &FemElement) -> &str {
    match element {
        FemElement::Bar { id, .. } | FemElement::Beam { id, .. } => id,
    }
}



/// 📏️ A cross-section — area in m², strong-axis moment of inertia `iy` in m⁴.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemSection {
    pub id: String,
    pub name: String,
    #[dsl(unit = "m2")]
    pub area: f64,
    #[dsl(unit = "m4")]
    pub iy: f64,
}

/// 🌀️ Grounded spring stiffnesses of a support in N/m and N·m/rad (per length of line, N/m per m, on a line support), zero meaning no spring on that DOF.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct FemSupportSpring {
    pub tx: f64,
    pub ty: f64,
    pub rz: f64,
}

impl FemSupportSpring {
    /// 🫙️ `true` when no DOF is sprung, the form the wire omits.
    pub fn is_zero(&self) -> bool {
        self.stiffnesses().iter().all(|(_, _, stiffness)| *stiffness == 0.0)
    }

    /// 🗂️ `(suffix, dof, stiffness)` in canonical DOF order; the suffix names the grounded spring `{support}_k{suffix}`.
    pub fn stiffnesses(&self) -> [(&'static str, FemDof, f64); 3] {
        [("tx", FemDof::Tx, self.tx), ("ty", FemDof::Ty, self.ty), ("rz", FemDof::Rz, self.rz)]
    }
}

/// 🧱️ The line a support is spread over: edge `index` of a region (outline edges, then hole edges), or the straight segment from the support's node to `end_node_id`. Empty for a point support.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct FemSupportEdge {
    pub region_id: String,
    pub index: usize,
    pub end_node_id: String,
}

impl FemSupportEdge {
    /// 🫙️ `true` for a point support.
    pub fn is_none(&self) -> bool {
        self.region_id.is_empty() && self.index == 0 && self.end_node_id.is_empty()
    }
}

/// 🔒️ A support of one node, or of every mesh node on a region edge or node-to-node segment: the DOFs held at zero (or at a `FemLoad::Prescribed` value) and the DOFs grounded through springs.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemSupport {
    pub id: String,
    pub node_id: String,
    #[value(deserialize_with="self::decode_fixed_dofs",deserialize_controlled_with="self::decode_fixed_dofs_controlled",retire_with="self::retire_fixed_dofs")]
    pub fixed: Vec<FemDof>,
    #[value(default, skip_serializing_if = "FemSupportSpring::is_zero")]
    pub spring: FemSupportSpring,
    #[value(default, skip_serializing_if = "FemSupportEdge::is_none")]
    pub edge: FemSupportEdge,
}

impl FemSupport {
    /// 🚫️ Why this support is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        let springs = self.spring.stiffnesses();
        let on_region = !self.edge.region_id.is_empty();
        let on_segment = !self.edge.end_node_id.is_empty();
        let on_line = on_region || on_segment;
        let reason = if !on_region && self.edge.index != 0 {
            "an edge index names an edge of a region"
        } else if on_region && on_segment {
            "a support lies on either a region edge or a segment"
        } else if on_region && !self.node_id.is_empty() {
            "a region edge support carries no node"
        } else if on_segment && (self.node_id.is_empty() || self.edge.end_node_id == self.node_id) {
            "a segment support needs two distinct nodes"
        } else if !on_line && self.node_id.is_empty() {
            "a support needs a node, a region edge or a segment"
        } else if springs.iter().any(|(_, _, stiffness)| !(stiffness.is_finite() && *stiffness >= 0.0)) {
            "a spring stiffness must be finite and non-negative"
        } else if on_line && (self.fixed.iter().any(|dof| !matches!(dof, FemDof::Tx | FemDof::Ty)) || self.spring.rz > 0.0) {
            "a line support holds only tx and ty"
        } else if springs.iter().any(|(_, dof, stiffness)| *stiffness > 0.0 && self.fixed.contains(dof)) {
            "a dof is either fixed or elastic"
        } else {
            return None;
        };
        Some(reason.to_string())
    }
}

/// 🏋️ A load of one load case, SI units in global axes: a nodal force or moment, a member line load (N/m), a normal pressure (Pa) over a meshed `FemRegion`, a traction (N/m) on one region edge varying linearly from its start to its end, a force (N) at a point inside a region, a temperature change (K) of a region or member, or a prescribed displacement (m, rad) of a restrained DOF.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
#[repr(u8)]
pub enum FemLoad {
    #[value(rename_all = "camelCase")]
    Nodal { id: String, node_id: String, dof: FemDof, value: f64 },
    #[value(rename_all = "camelCase")]
    MemberUdl { id: String, element_id: String, wx: f64, wy: f64 },
    #[value(rename_all = "camelCase")]
    Area { id: String, region_id: String, pressure: f64 },
    #[value(rename_all = "camelCase")]
    Edge { id: String, region_id: String, edge: usize, fx0: f64, fy0: f64, fx1: f64, fy1: f64 },
    #[value(rename_all = "camelCase")]
    Point { id: String, region_id: String, x: f64, y: f64, fx: f64, fy: f64 },
    #[value(rename_all = "camelCase")]
    Thermal { id: String, region_id: String, delta_t: f64 },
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
            FemLoad::MemberUdl { wx, wy, .. } => finite(&[*wx, *wy]),
            FemLoad::Area { pressure, .. } => pressure.is_finite(),
            FemLoad::Edge { fx0, fy0, fx1, fy1, .. } => finite(&[*fx0, *fy0, *fx1, *fy1]),
            FemLoad::Point { x, y, fx, fy, .. } => finite(&[*x, *y, *fx, *fy]),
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
        | FemLoad::Edge { id, .. }
        | FemLoad::Point { id, .. }
        | FemLoad::Thermal { id, .. }
        | FemLoad::MemberThermal { id, .. }
        | FemLoad::Prescribed { id, .. } => id,
    }
}

/// 📦️ A named set of loads applied together for one analysis run, optionally including self-weight.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemLoadCase {
    pub id: String,
    pub name: String,
    #[dsl(statements, block)]
    pub loads: Vec<FemLoad>,
    pub self_weight: bool,
}

/// 🟩️ A meshed continuum region — a polygon (with optional holes) filled with `Tri3Cst` elements at
/// solve time (see `semio_s_artifact_fem_2d_engine::fem2d_engine::meshing::build_nodes_and_elements`).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemRegion {
    pub id: String,
    pub name: String,
    pub outline: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
    pub thickness: f64,
    pub material_id: String,
    pub mesh_size: f64,
}

impl FemRegion {
    /// 📐️ Edges `(start, end)` in index order: the outline edges, then every hole's edges.
    pub fn edges(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        std::iter::once(&self.outline).chain(&self.holes).flat_map(|ring| (0..ring.len()).map(move |at| (ring[at], ring[(at + 1) % ring.len()])))
    }
}

/// 🔗️ One combination term — a referenced load case (or nested combination) id and its scale
/// factor. A named record instead of a bare `(String, f64)` tuple: the DSL engine's `DslField`
/// binding has no impl for raw Rust tuples, only for named types deriving `DslRecord`/`DslScalar`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemCombinationTerm {
    pub case_id: String,
    pub factor: f64,
}

/// 🧮️ A linear combination of load cases — terms superposed by `fem2d_solve_all`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemCombination {
    pub id: String,
    pub name: String,
    pub terms: Vec<FemCombinationTerm>,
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

macro_rules! keyed_by {
    ($($row:ty => $field:ident),*) => {$(
        impl protocol::list_delta::Keyed for $row {
            type Key = String;
            fn key(&self) -> String {
                self.$field.clone()
            }
        }
    )*};
}
keyed_by!(FemSection => id, FemSupport => id, FemLoadCase => id, FemRegion => id, FemCombination => id, FemCombinationTerm => case_id);

/// 🎚️ What an absent analysis setting means.
pub mod defaults {
    use super::{FemFormulation, FemPreconditioner, FemSolver};
    pub const fn solver() -> FemSolver {
        FemSolver::Direct
    }
    pub const fn tolerance() -> f64 {
        1e-8
    }
    pub const fn max_iterations() -> usize {
        10_000
    }
    pub const fn preconditioner() -> FemPreconditioner {
        FemPreconditioner::Ssor
    }
    pub const fn residual_limit() -> f64 {
        1e-6
    }
    pub const fn eigen_tolerance() -> f64 {
        1e-6
    }
    pub const fn eigen_max_iterations() -> usize {
        30
    }
    pub const fn formulation() -> FemFormulation {
        FemFormulation::PlaneStress
    }
}

/// ⚙️ Analysis settings — mode counts, the viewport deformation scale and the numerical knobs; an absent knob means its entry in [`defaults`]. `deformation_scale` exaggerates the drawn static displacements only.
///
/// 🔗️ Shared by FEM 2D and FEM 3D; `formulation` is meaningful for planar documents only.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FemAnalysisSettings {
    pub modal_count: usize,
    pub buckling_count: usize,
    pub deformation_scale: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub solver: Option<FemSolver>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub preconditioner: Option<FemPreconditioner>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub residual_limit: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub eigen_tolerance: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub eigen_max_iterations: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub formulation: Option<FemFormulation>,
}

impl Default for FemAnalysisSettings {
    fn default() -> Self {
        Self { modal_count: 3, buckling_count: 3, deformation_scale: 50.0, solver: None, tolerance: None, max_iterations: None, preconditioner: None, residual_limit: None, eigen_tolerance: None, eigen_max_iterations: None, formulation: None }
    }
}

impl FemAnalysisSettings {
    pub fn solver(&self) -> FemSolver {
        self.solver.unwrap_or_else(defaults::solver)
    }
    pub fn tolerance(&self) -> f64 {
        self.tolerance.unwrap_or_else(defaults::tolerance)
    }
    pub fn max_iterations(&self) -> usize {
        self.max_iterations.unwrap_or_else(defaults::max_iterations)
    }
    pub fn preconditioner(&self) -> FemPreconditioner {
        self.preconditioner.unwrap_or_else(defaults::preconditioner)
    }
    pub fn residual_limit(&self) -> f64 {
        self.residual_limit.unwrap_or_else(defaults::residual_limit)
    }
    pub fn eigen_tolerance(&self) -> f64 {
        self.eigen_tolerance.unwrap_or_else(defaults::eigen_tolerance)
    }
    pub fn eigen_max_iterations(&self) -> usize {
        self.eigen_max_iterations.unwrap_or_else(defaults::eigen_max_iterations)
    }
    pub fn formulation(&self) -> FemFormulation {
        self.formulation.unwrap_or_else(defaults::formulation)
    }

    /// 🚫️ The first range these settings break.
    pub fn violation(&self) -> Option<String> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let reason = if self.modal_count < 1 {
            "at least one modal mode is needed"
        } else if self.buckling_count < 1 {
            "at least one buckling mode is needed"
        } else if !positive(self.deformation_scale) {
            "the deformation scale must be finite and positive"
        } else if !positive(self.tolerance()) || !positive(self.residual_limit()) || !positive(self.eigen_tolerance()) {
            "tolerances and limits must be finite and positive"
        } else if self.max_iterations() == 0 || self.eigen_max_iterations() == 0 {
            "iteration limits must be at least 1"
        } else {
            return None;
        };
        Some(reason.to_string())
    }
}

/// 🚨️ Singularity detection and refinement of the mesher; an absent radius grades over three surrounding sizes.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[dsl(keyword = "singularities")]
pub struct FemSingularitySettings {
    pub mode: FemSingularityMode,
    pub corner_angle: f64,
    pub size_ratio: f64,
    #[value(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    pub point_loads: bool,
    pub point_supports: bool,
}

impl Default for FemSingularitySettings {
    fn default() -> Self {
        Self { mode: FemSingularityMode::Refine, corner_angle: 200.0, size_ratio: 0.2, radius: None, point_loads: true, point_supports: true }
    }
}

/// 🪜️ Error-driven refinement: the target relative energy-norm error in percent, the pass limit, the reach around singularities left out of the error measure and the growth cap of one pass.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[dsl(keyword = "adaptive")]
pub struct FemAdaptiveSettings {
    pub enabled: bool,
    pub target_error: f64,
    pub max_iterations: u32,
    pub singular_reach: f64,
    pub pass_growth: f64,
}

impl Default for FemAdaptiveSettings {
    fn default() -> Self {
        Self { enabled: false, target_error: 5.0, max_iterations: 3, singular_reach: 2.0, pass_growth: 4.0 }
    }
}

/// 🎯️ Where a local mesh size applies: a node, a member, the footprint of a region or a point.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
#[repr(u8)]
pub enum FemMeshTarget {
    Node { id: String },
    Element { id: String },
    Region { id: String },
    Point { at: [f64; 2] },
}

impl FemMeshTarget {
    /// 🚫️ Why this target is inadmissible on its own, without looking at the document.
    pub fn violation(&self) -> Option<String> {
        match self {
            FemMeshTarget::Node { id } | FemMeshTarget::Element { id } | FemMeshTarget::Region { id } => id.is_empty().then(|| "a mesh size target names an entity".to_string()),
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

pub use semio_s_fem_node::planar::FemNode;

pub use semio_s_fem_node::planar::FemNodeValue;

pub use semio_s_fem_material::planar::FemMaterial;

pub use semio_s_fem_material::planar::FemMaterialValue;

