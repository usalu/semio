//! 🧊️ `Nest3dSnapshot`, the persisted 3D packing problem and its placements. Units are millimetres, kilograms and degrees; z is up.
//! Solver state is never stored here.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use store::os_store::artifact_child::ArtifactChild;

/// 🪪️ The document schema id.
pub const NEST3D_DOCUMENT_SCHEMA: &str = "s.nest.nest3d";

/// 🎨️ Straight 8-bit RGBA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// 🧱️ Geometry of a part. `meshChild` is a composed `s.stdio.semio@v1/mesh` child.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Shape3d {
    Box { width: f64, depth: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32> },
    MeshChild { child: ArtifactChild<SemioMeshSnapshot> },
}

impl Default for Shape3d {
    fn default() -> Self {
        Self::Box { width: 100.0, depth: 100.0, height: 100.0 }
    }
}

/// 🛢️ Geometry of a container; a cylinder's floor centre is at (radius, radius).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum ContainerShape3d {
    Box { width: f64, depth: f64, height: f64 },
    Cylinder { radius: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32> },
    MeshChild { child: ArtifactChild<SemioMeshSnapshot> },
}

impl Default for ContainerShape3d {
    fn default() -> Self {
        Self::Box { width: 1000.0, depth: 1000.0, height: 1000.0 }
    }
}

/// 🧭️ Which rotations the solver may apply to a part.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Orientation3d {
    Fixed,
    #[default]
    Upright,
    Quarter,
    List { quaternions: Vec<Vec<f64>> },
    Free,
}

/// 📦️ One part type with its quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Part3d {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub shape: Shape3d,
    pub quantity: u32,
    #[value(default)]
    pub priority: i32,
    #[value(default)]
    pub value: f64,
    #[value(default)]
    pub mass: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub centre_of_mass: Option<Vec<f64>>,
    #[value(default)]
    pub orientation: Orientation3d,
    #[value(default)]
    pub stackable: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_load: Option<f64>,
    #[value(default)]
    pub fragile: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub unload_order: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<f64>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_container_ids: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// 🚧️ An axis-aligned blocked volume inside a container.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Obstacle {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
}

/// 🚪️ The side a container is loaded from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum LoadingSide {
    PlusX,
    MinusX,
    PlusY,
    MinusY,
    #[default]
    Top,
}

/// 🗳️ One container type with its quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Container3d {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub shape: ContainerShape3d,
    #[value(default)]
    pub obstacles: Vec<Obstacle>,
    pub quantity: u32,
    #[value(default)]
    pub cost: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_mass: Option<f64>,
    #[value(default)]
    pub wall_clearance: f64,
    #[value(default)]
    pub loading_side: LoadingSide,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}

/// 🎯️ What a run optimises; `MinimiseExtent` is the used height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Objective3d {
    MinimiseExtent,
    #[default]
    MinimiseCount,
    MinimiseCost,
    MaximiseValue,
}

/// ⚖️ Largest horizontal offset of the loaded centre of mass from the floor centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Balance {
    pub max_offset_x: f64,
    pub max_offset_y: f64,
}

/// 📏️ The packing rules of a document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Rules3d {
    pub clearance: f64,
    pub objective: Objective3d,
    pub min_support_ratio: f64,
    pub gravity: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub balance: Option<Balance>,
    pub lifo_unload: bool,
    pub no_interlocking: bool,
    pub cavity_nesting: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub work_limit: Option<u64>,
    pub seed: u64,
}

impl Default for Rules3d {
    fn default() -> Self {
        Self { clearance: 0.0, objective: Objective3d::default(), min_support_ratio: 0.8, gravity: true, balance: None, lifo_unload: false, no_interlocking: false, cavity_nesting: false, work_limit: None, seed: 0 }
    }
}

/// 📐️ World position of a part: `rotate(q, local) + (x, y, z)`.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Pose3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub qx: f64,
    pub qy: f64,
    pub qz: f64,
    pub qw: f64,
}

impl Default for Pose3d {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, qx: 0.0, qy: 0.0, qz: 0.0, qw: 1.0 }
    }
}

/// 📍️ One placed copy, keyed by `(partId, copy)`.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Placement3d {
    pub part_id: String,
    pub copy: u32,
    pub container_id: String,
    pub container_copy: u32,
    pub pose: Pose3d,
    pub pinned: bool,
}

/// 🔑️ The key of one placement.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PlacementKey {
    pub part_id: String,
    pub copy: u32,
}

impl Placement3d {
    /// 🔑️ This placement's key.
    pub fn placement_key(&self) -> PlacementKey {
        PlacementKey { part_id: self.part_id.clone(), copy: self.copy }
    }
}

/// 🧊️ The document.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.nest.nest3d")]
pub struct Nest3dSnapshot {
    #[state(artifact)]
    #[value(default)]
    #[child(kind = "s.stdio.semio")]
    pub parts: Vec<Part3d>,
    #[state(artifact)]
    #[value(default)]
    #[child(kind = "s.stdio.semio")]
    pub containers: Vec<Container3d>,
    #[state(artifact)]
    pub rules: Rules3d,
    #[state(artifact)]
    #[value(default)]
    pub placements: Vec<Placement3d>,
}

impl Nest3dSnapshot {
    /// 🔤️ The canonical order: parts and containers by id, placements by `(partId, copy)`.
    pub fn canonicalize(&mut self) {
        self.parts.sort_by(|a, b| a.id.cmp(&b.id));
        self.containers.sort_by(|a, b| a.id.cmp(&b.id));
        self.placements.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy)));
    }

    /// 🔎️ The part with this id.
    pub fn part(&self, id: &str) -> Option<&Part3d> {
        self.parts.iter().find(|part| part.id == id)
    }

    /// 🔎️ The container with this id.
    pub fn container(&self, id: &str) -> Option<&Container3d> {
        self.containers.iter().find(|container| container.id == id)
    }

    /// ✅️ Whether a placement names an existing part copy and container copy.
    pub fn admits(&self, placement: &Placement3d) -> bool {
        self.part(&placement.part_id).is_some_and(|part| placement.copy < part.quantity) && self.container(&placement.container_id).is_some_and(|container| placement.container_copy < container.quantity)
    }

    /// 🧾️ The first reason this document is not well formed.
    pub fn validate(&self) -> Result<(), String> {
        fn unique<'a>(ids: impl Iterator<Item = &'a String>, what: &str) -> Result<(), String> {
            let mut seen = std::collections::BTreeSet::new();
            for id in ids {
                if !seen.insert(id) {
                    return Err(format!("duplicate {what} \"{id}\""));
                }
            }
            Ok(())
        }
        unique(self.parts.iter().map(|part| &part.id), "part")?;
        unique(self.containers.iter().map(|container| &container.id), "container")?;
        self.parts.iter().try_for_each(Part3d::validate)?;
        self.containers.iter().try_for_each(Container3d::validate)?;
        self.rules.validate()?;
        let mut keys = std::collections::BTreeSet::new();
        for placement in &self.placements {
            if !keys.insert(placement.placement_key()) || !self.admits(placement) {
                return Err(format!("placement {}#{} is duplicate or names a missing part or container copy", placement.part_id, placement.copy));
            }
            placement.pose.validate()?;
        }
        Ok(())
    }
}

fn positive(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite() && *value > 0.0)
}

fn non_negative(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite() && *value >= 0.0)
}

fn mesh(positions: &[f64], indices: &[u32]) -> bool {
    positions.len() % 3 == 0 && indices.len() % 3 == 0 && !indices.is_empty() && positions.iter().all(|value| value.is_finite()) && indices.iter().all(|index| (*index as usize) < positions.len() / 3)
}

impl Part3d {
    /// ✅️ Whether the part's own fields are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let shape = match &self.shape {
            Shape3d::Box { width, depth, height } => positive(&[*width, *depth, *height]),
            Shape3d::Mesh { positions, indices } => mesh(positions, indices),
            Shape3d::MeshChild { child } => !child.child_id.is_empty(),
        };
        let orientation = match &self.orientation {
            Orientation3d::List { quaternions } => !quaternions.is_empty() && quaternions.iter().all(|q| q.len() == 4 && q.iter().all(|v| v.is_finite())),
            _ => true,
        };
        let numbers = non_negative(&[self.mass, self.clearance.unwrap_or(0.0), self.max_load.unwrap_or(0.0)]) && self.value.is_finite() && self.centre_of_mass.as_ref().is_none_or(|c| c.len() == 3 && c.iter().all(|v| v.is_finite()));
        (!self.id.is_empty() && shape && orientation && numbers).then_some(()).ok_or_else(|| format!("part \"{}\" is not well formed", self.id))
    }
}

impl Container3d {
    /// ✅️ Whether the container's own fields are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let shape = match &self.shape {
            ContainerShape3d::Box { width, depth, height } => positive(&[*width, *depth, *height]),
            ContainerShape3d::Cylinder { radius, height } => positive(&[*radius, *height]),
            ContainerShape3d::Mesh { positions, indices } => mesh(positions, indices),
            ContainerShape3d::MeshChild { child } => !child.child_id.is_empty(),
        };
        let obstacles = self.obstacles.iter().all(|o| !o.id.is_empty() && [o.x, o.y, o.z].iter().all(|v| v.is_finite()) && positive(&[o.width, o.depth, o.height]));
        let numbers = non_negative(&[self.cost, self.wall_clearance, self.max_mass.unwrap_or(0.0)]);
        (!self.id.is_empty() && shape && obstacles && numbers).then_some(()).ok_or_else(|| format!("container \"{}\" is not well formed", self.id))
    }
}

impl Rules3d {
    /// ✅️ Whether the rules are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let balance = self.balance.is_none_or(|b| non_negative(&[b.max_offset_x, b.max_offset_y]));
        (non_negative(&[self.clearance]) && (0.0..=1.0).contains(&self.min_support_ratio) && balance).then_some(()).ok_or_else(|| "rules are not well formed".to_string())
    }
}

impl Pose3d {
    /// ✅️ Finite coordinates and a unit quaternion.
    pub fn validate(&self) -> Result<(), String> {
        let norm = self.qx * self.qx + self.qy * self.qy + self.qz * self.qz + self.qw * self.qw;
        ([self.x, self.y, self.z].iter().all(|v| v.is_finite()) && (norm - 1.0).abs() < 1e-6).then_some(()).ok_or_else(|| "pose is not finite with a unit quaternion".to_string())
    }
}

macro_rules! mesh_child_field {
    ($($row:ty => $shape:ty),*) => {$(
        /// 🧸️ Projects the row through its shape.
        impl semio_framework_schema_composition::ChildFieldRefs for $row {
            const MANY: bool = false;
            fn visit_child_field<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, slot: &'static str, visitor: &mut V) -> Result<(), V::Error> {
                visitor.step()?;
                semio_framework_schema_composition::ChildFieldRefs::visit_child_field(&self.shape, slot, visitor)
            }
        }
        /// 🧸️ Only a `meshChild` shape owns a child identity.
        impl semio_framework_schema_composition::ChildFieldRefs for $shape {
            const MANY: bool = false;
            fn visit_child_field<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, slot: &'static str, visitor: &mut V) -> Result<(), V::Error> {
                visitor.step()?;
                match self {
                    Self::MeshChild { child } => semio_framework_schema_composition::ChildFieldRefs::visit_child_field(child, slot, visitor),
                    _ => Ok(()),
                }
            }
        }
        /// 👁️ Admits the row's mesh child into the captured source.
        impl<R: semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for $row {
            fn admit_child_field(&self, slot: &'static str, source: &mut R) -> Result<(), R::Error> {
                source.step()?;
                semio_framework_schema_composition::ChildFieldReadAdmission::admit_child_field(&self.shape, slot, source)
            }
        }
        /// 👁️ Retains the exact mesh snapshot type at the source admission.
        impl<R: semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for $shape {
            fn admit_child_field(&self, slot: &'static str, source: &mut R) -> Result<(), R::Error> {
                source.step()?;
                if let Self::MeshChild { child } = self {
                    source.step()?;
                    source.child::<SemioMeshSnapshot>(slot, semio_framework_schema_composition::ChildRefFields { child_id: &child.child_id, artifact_id: &child.target.artifact_id, artifact_kind: &child.target.dialect.artifact_kind, standard: &child.target.dialect.standard, subset: &child.target.dialect.subset })?;
                }
                Ok(())
            }
        }
    )*};
}

mesh_child_field!(Part3d => Shape3d, Container3d => ContainerShape3d);

impl semio_os_kernel::list_delta::Keyed for Part3d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl semio_os_kernel::list_delta::Keyed for Container3d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl semio_os_kernel::list_delta::Keyed for Placement3d {
    type Key = String;
    fn key(&self) -> String {
        format!("{}#{}", self.part_id, self.copy)
    }
}
