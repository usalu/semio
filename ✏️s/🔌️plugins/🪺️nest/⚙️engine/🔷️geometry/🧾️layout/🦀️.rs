//! 🧾️ Planar placement values shared by geometry and solver clients.

#[path = "✂️cut-geometry/🦀️.rs"]
mod cut_geometry;
pub use cut_geometry::{placed_rings, rectangular_remnants, ring_encloses, shared_cut_length};

use semio_s_plugin_nest_foundation::{Hold, InstanceId, StockId};

/// 🧭️ Mirror (x to -x), rotate by `angle` radians, then move to `(x, y)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanarPose {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub mirrored: bool,
}

impl PlanarPose {
    /// ✅️ Whether the position and angle are finite.
    pub fn finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.angle.is_finite() }
}

/// 📌️ One placed instance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanarPlacement {
    pub instance: InstanceId,
    pub stock: StockId,
    pub pose: PlanarPose,
    pub hold: Hold,
}

/// 🔪️ How a layout is cut.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CutPlan {
    /// 📏️ Total cutter travel along contours, with shared straight edges counted once under common-line cutting.
    pub length: f64,
    pub shared_length: f64,
    pub pierces: u32,
    /// 📋️ Sheet by sheet, nearest part next; holes are cut before the outline of their part.
    pub order: Vec<InstanceId>,
}

/// ♻️ A rectangle of sheet left over for later jobs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Remnant {
    pub stock: StockId,
    pub min: crate::problem::Point,
    pub max: crate::problem::Point,
}

impl Remnant {
    /// 📐️ Area of the leftover.
    pub fn area(&self) -> f64 { (self.max[0] - self.min[0]) * (self.max[1] - self.min[1]) }
}
