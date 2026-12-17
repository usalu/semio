//! 🌀️ A top-entry twist-drill plan over an aligned certified blank.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use crate::ValidationContext;
use semio_framework_3d_brep_engine::Brep;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, StockMaterial};

/// 📐️ A full-diameter blind depth, or a full breakthrough beyond the underside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrillStop {
    Blind { bore_depth: f64, remaining_web: f64 },
    Through { clearance: f64 },
}

/// 🛠️ Installed bit dimensions and available quill or spindle travel.
#[derive(Clone, Copy, Debug)]
pub struct TwistDrillTool {
    pub radius: f64,
    pub point_angle: f64,
    pub fluted_depth: f64,
    pub stroke: f64,
    pub required_material: StockMaterial,
}

/// 📏️ The cutting envelope at the full feed position and the volume removed inside the blank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwistDrillPlan {
    stock: [[f64; 3]; 2],
    pub entry: [f64; 3],
    pub radius: f64,
    pub point_length: f64,
    pub feed: f64,
    pub shoulder_z: f64,
    pub tip_z: f64,
    pub flute_top_z: f64,
    pub removed_volume: f64,
    pub through: bool,
}

impl TwistDrillPlan {
    /// 📦️ Evaluates installed capability rules against the selected blank and certified entry.
    pub fn validation_context(&self) -> ValidationContext {
        let [min, max] = self.stock;
        let [stock_width, stock_depth, stock_height] = std::array::from_fn(|axis| max[axis] - min[axis]);
        let pose = Pose { position: std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis])), ..Pose::default() };
        ValidationContext { stock_width, stock_depth, stock_height, placement: None }.with_world_placement(&pose, self.entry)
    }
}

/// 🧱️ Keeps the drill's swept column clear of every neighboring member.
pub fn twist_drill_clear(plan: &TwistDrillPlan, occupied: impl IntoIterator<Item=[[f64;3];2]>) -> bool {
    let [x, y, _] = plan.entry;
    let approach_top = plan.flute_top_z + plan.feed;
    occupied.into_iter().all(|[min,max]| {
        if !min.into_iter().chain(max).all(f64::is_finite) || (0..3).any(|axis| min[axis]>=max[axis]) { return false; }
        if min[2] >= approach_top || max[2] <= plan.tip_z { return true; }
        (x-x.clamp(min[0],max[0])).hypot(y-y.clamp(min[1],max[1]))>=plan.radius
    })
}

/// 🎯️ Checks the fitted full-diameter hole, usable flute, stroke, and blind web or through clearance.
pub fn resolve_twist_drill(
    stock: [[f64; 3]; 2], material: Option<StockMaterial>, tool: TwistDrillTool, stop: DrillStop, pose: &Pose,
) -> Option<TwistDrillPlan> {
    let [min, max] = stock;
    let [x, y, z] = pose.position;
    let TwistDrillTool { radius, point_angle, fluted_depth, stroke, required_material } = tool;
    let tolerance = annular_drill_tolerance();
    if material != Some(required_material) || !matches!(required_material, StockMaterial::MildSteel | StockMaterial::Timber)
        || pose.angle != 0.0 || !pose.position.into_iter().chain(pose.axis).chain(min).chain(max).all(f64::is_finite)
        || (0..3).any(|axis| max[axis] - min[axis] <= tolerance) || (z - max[2]).abs() > tolerance
        || ![radius, fluted_depth, stroke].into_iter().all(|length| length.is_finite() && length > tolerance)
        || !point_angle.is_finite() || !(0.0..std::f64::consts::PI).contains(&point_angle) || point_angle == 0.0
        || x - radius <= min[0] + tolerance || x + radius >= max[0] - tolerance
        || y - radius <= min[1] + tolerance || y + radius >= max[1] - tolerance { return None; }
    let thickness = max[2] - min[2];
    let point_length = radius / (0.5 * point_angle).tan();
    if !point_length.is_finite() || point_length <= tolerance { return None; }
    let (shoulder_feed, removed_length, through) = match stop {
        DrillStop::Blind { bore_depth, remaining_web } => {
            if ![bore_depth, remaining_web].into_iter().all(|length| length.is_finite() && length > tolerance)
                || bore_depth + point_length + remaining_web > thickness { return None; }
            (bore_depth, bore_depth + point_length / 3.0, false)
        }
        DrillStop::Through { clearance } => {
            if !clearance.is_finite() || clearance <= tolerance { return None; }
            (thickness + clearance, thickness, true)
        }
    };
    let feed = shoulder_feed + point_length;
    let shoulder_z = max[2] - shoulder_feed;
    let tip_z = shoulder_z - point_length;
    let flute_top_z = shoulder_z + fluted_depth;
    let removed_volume = std::f64::consts::PI * radius * radius * removed_length;
    if shoulder_feed > fluted_depth || feed > stroke
        || ![feed, shoulder_z, tip_z, flute_top_z, removed_volume].into_iter().all(f64::is_finite)
        || removed_volume <= 0.0 { return None; }
    Some(TwistDrillPlan { stock, entry: [x, y, max[2]], radius, point_length, feed, shoulder_z, tip_z, flute_top_z, removed_volume, through })
}
