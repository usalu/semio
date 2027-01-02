//! 🧱️ Rules and physical placement values of a 3D nesting document.

use semio_framework_value_derive::{FromValue, ToValue};

fn non_negative(values: &[f64]) -> bool { values.iter().all(|v| v.is_finite() && *v >= 0.0) }

fn positive(values: &[f64]) -> bool { values.iter().all(|v| v.is_finite() && *v > 0.0) }

/// 🎨️ Straight 8-bit RGBA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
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

impl Obstacle {
    /// ✅️ Admits a finite obstacle with positive dimensions and an identifier.
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty() && [self.x, self.y, self.z].iter().all(|value| value.is_finite())
            && positive(&[self.width, self.depth, self.height])
    }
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

/// 🎯️ What a run optimises; `MinimiseExtent` is the used height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Objective3d {
    MinimiseExtent,
    #[default]
    MinimiseCount,
    MinimiseCost,
    MaximiseValue,
    SubsetSum,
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
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target_volume: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub search_lanes: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stall_rounds: Option<u32>,
}

impl Default for Rules3d {
    fn default() -> Self {
        Self { clearance: 0.0, objective: Objective3d::default(), min_support_ratio: 0.8, gravity: true, balance: None, lifo_unload: false, no_interlocking: false, cavity_nesting: false, work_limit: None, seed: 0, target_volume: None, search_lanes: None, stall_rounds: None }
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

impl Rules3d {
    /// ✅️ Whether the rules are well formed.
    pub fn validate(&self) -> Result<(), String> {
        let balance = self.balance.is_none_or(|b| non_negative(&[b.max_offset_x, b.max_offset_y]));
        if self.target_volume.is_some_and(|v| !v.is_finite() || v <= 0.0) || (self.objective == Objective3d::SubsetSum && self.target_volume.is_none()) {
            return Err("Subset sum needs a positive target volume".to_string());
        }
        let search = self.search_lanes.is_none_or(|n| (1..=16).contains(&n)) && self.stall_rounds.is_none_or(|n| (1..=10_000).contains(&n));
        (non_negative(&[self.clearance]) && (0.0..=1.0).contains(&self.min_support_ratio) && balance && search).then_some(()).ok_or_else(|| "rules are not well formed".to_string())
    }
}

impl Pose3d {
    /// ✅️ Finite coordinates and a unit quaternion.
    pub fn validate(&self) -> Result<(), String> {
        let norm = self.qx * self.qx + self.qy * self.qy + self.qz * self.qz + self.qw * self.qw;
        ([self.x, self.y, self.z].iter().all(|v| v.is_finite()) && (norm - 1.0).abs() < 1e-6).then_some(()).ok_or_else(|| "pose is not finite with a unit quaternion".to_string())
    }
}

impl semio_os_kernel::list_delta::Keyed for PlacementKey {
    type Key = String;
    fn key(&self) -> String { format!("{}#{}", self.part_id, self.copy) }
}

impl semio_os_kernel::list_delta::Keyed for Placement3d {
    type Key = String;
    fn key(&self) -> String {
        format!("{}#{}", self.part_id, self.copy)
    }
}

