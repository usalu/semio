//! 🔩️ Bounded installation envelope for a blind rivet in two contacting, through-bored sheets.

use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
use p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate;
use semio_s_artifact_process_process3d_records::document_records::{Pose, ProcessMeasure, StockMaterial};

/// 📐️ A live sheet and its topologically certified cylindrical opening.
#[derive(Clone, Copy, Debug)]
pub struct RivetSheet<'id, 'bore> {
    pub id: &'id str,
    pub material: StockMaterial,
    pub bore: &'bore OpenBoreCertificate,
}

/// 🛠️ Dimensions and grip range of the installed rivet and nose.
#[derive(Clone, Copy, Debug)]
pub struct BlindRivetTool {
    pub shank_radius: f64,
    pub body_length: f64,
    pub mandrel_radius: f64,
    pub min_grip: f64,
    pub max_grip: f64,
    pub min_radial_clearance: f64,
    pub max_radial_clearance: f64,
    pub head_radius: f64,
    pub head_height: f64,
    pub upset_radius: f64,
    pub upset_height: f64,
    pub nose_radius: f64,
    pub nose_length: f64,
}

/// 🧰️ Reads the installed rivet and nose dimensions from a durable operation.
pub fn tool_from_measure(measure: &ProcessMeasure) -> Option<BlindRivetTool> {
    let ProcessMeasure::BlindRivet { shank_radius, body_length, mandrel_radius, min_grip, max_grip, min_radial_clearance, max_radial_clearance,
        head_radius, head_height, upset_radius, upset_height, nose_radius, nose_length, .. } = measure else { return None };
    Some(BlindRivetTool {
        shank_radius: *shank_radius,
        body_length: *body_length,
        mandrel_radius: *mandrel_radius,
        min_grip: *min_grip,
        max_grip: *max_grip,
        min_radial_clearance: *min_radial_clearance,
        max_radial_clearance: *max_radial_clearance,
        head_radius: *head_radius,
        head_height: *head_height,
        upset_radius: *upset_radius,
        upset_height: *upset_height,
        nose_radius: *nose_radius,
        nose_length: *nose_length,
    })
}

/// ↕️ Axial access verified above the factory head and below the blind side.
#[derive(Clone, Copy, Debug)]
pub struct RivetAccess {
    pub above: f64,
    pub below: f64,
}

/// 🔵 A coaxial transition between two radii over an axial interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RivetSection {
    pub z: [f64; 2],
    pub radius: [f64; 2],
}

/// 🤝️ An installation that keeps both members and places a separate rivet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlindRivetPlan<'a> {
    pub members: [&'a str; 2],
    pub center: [f64; 2],
    pub contact_z: f64,
    pub grip: f64,
    pub lumen_radius: f64,
    pub factory_head: RivetSection,
    pub shank: RivetSection,
    pub blind_upset: RivetSection,
    pub nose: RivetSection,
}

/// 📏️ Bounds axial approach and setting travel against other live member envelopes.
pub fn rivet_access(
    center: [f64; 2], levels: [f64; 2], tool: BlindRivetTool,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Option<RivetAccess> {
    let [bottom, top] = levels;
    let [nose, shank, upset, head] = [tool.nose_radius, tool.shank_radius, tool.upset_radius, tool.head_radius];
    if !center.into_iter().chain(levels).all(f64::is_finite) || bottom >= top
        || ![nose, shank, upset, head].into_iter().all(|radius| radius.is_finite() && radius > 0.0) { return None; }
    let mut access = RivetAccess { above: f64::MAX, below: f64::MAX };
    for [min, max] in occupied {
        if !min.into_iter().chain(max).all(f64::is_finite) || (0..3).any(|axis| min[axis] >= max[axis]) { return None; }
        let [dx, dy] = std::array::from_fn(|axis| center[axis] - center[axis].clamp(min[axis], max[axis]));
        let distance = dx.hypot(dy);
        if distance < shank && min[2] < top && max[2] > bottom { return None; }
        if distance < nose.max(head) && max[2] > top {
            access.above = access.above.min((min[2] - top).max(0.0));
        }
        if distance < upset.max(shank) && min[2] < bottom {
            access.below = access.below.min((bottom - max[2]).max(0.0));
        }
    }
    Some(access)
}

/// 📍️ Snaps a nearby pointer to the actual bore axis on the accessible sheet face.
pub fn snap_rivet_pose(lower: &OpenBoreCertificate, upper: &OpenBoreCertificate, tool: BlindRivetTool, pointer: &Pose) -> Option<Pose> {
    let top = upper.origin[2] + upper.dimensions[2];
    let reach = tool.nose_length.max(top - lower.origin[2]);
    let [x, y, z] = pointer.position;
    if ![x, y, z, top, upper.radius, reach].into_iter().all(f64::is_finite)
        || (x - upper.center[0]).hypot(y - upper.center[1]) > 2.0 * upper.radius
        || (z - top).abs() > reach { return None; }
    Some(Pose { position: [upper.center[0], upper.center[1], top], ..pointer.clone() })
}

/// 🎯️ Requires an uninterrupted aligned opening, bounded grip and clear access for both sides.
pub fn resolve_blind_rivet<'a>(lower: RivetSheet<'a, '_>, upper: RivetSheet<'a, '_>, tool: BlindRivetTool, access: RivetAccess, pose: &Pose) -> Option<BlindRivetPlan<'a>> {
    let BlindRivetTool { shank_radius, body_length, mandrel_radius, min_grip, max_grip, min_radial_clearance, max_radial_clearance,
        head_radius, head_height, upset_radius, upset_height, nose_radius, nose_length } = tool;
    let tolerance = annular_drill_tolerance();
    let dimensions = [shank_radius, body_length, mandrel_radius, min_grip, max_grip, min_radial_clearance, max_radial_clearance,
        head_radius, head_height, upset_radius, upset_height, nose_radius, nose_length];
    if lower.id.is_empty() || upper.id.is_empty() || lower.id == upper.id || lower.material != StockMaterial::MildSteel
        || upper.material != StockMaterial::MildSteel || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).all(|value| value.is_finite())
        || !dimensions.into_iter().all(|value| value.is_finite() && value > tolerance)
        || min_grip > max_grip || max_grip > body_length - upset_height || shank_radius - mandrel_radius <= tolerance || min_radial_clearance > max_radial_clearance
        || head_radius <= shank_radius || upset_radius <= shank_radius || nose_radius < head_radius
        || ![access.above, access.below].into_iter().all(f64::is_finite)
        || access.above < nose_length + head_height { return None; }
    let top = |bore: &OpenBoreCertificate| bore.origin[2] + bore.dimensions[2];
    let [x, y, z] = pose.position;
    let bottom = lower.bore.origin[2];
    let contact_z = top(lower.bore);
    let sheet_top = top(upper.bore);
    let grip = sheet_top - bottom;
    let protrusion = body_length - grip;
    if ![bottom, contact_z, sheet_top, grip, protrusion].into_iter().all(f64::is_finite)
        || contact_z != upper.bore.origin[2] || (sheet_top - z).abs() > tolerance
        || !(min_grip..=max_grip).contains(&grip) || protrusion < upset_height || protrusion > access.below { return None; }
    for (sheet, bearing_radius) in [(lower, upset_radius), (upper, head_radius)] {
        let bore = sheet.bore;
        let clearance = bore.radius - shank_radius;
        if !bore.origin.into_iter().chain(bore.center).all(f64::is_finite)
            || !bore.dimensions.into_iter().all(|size| size.is_finite() && size > tolerance)
            || !bore.radius.is_finite() || !(min_radial_clearance..=max_radial_clearance).contains(&clearance)
            || (bore.center[0] - x).hypot(bore.center[1] - y) > tolerance || bore.radius + tolerance >= bearing_radius
            || [x, y].into_iter().enumerate().any(|(axis, value)| {
                let edge = (3.0 * shank_radius).max(bearing_radius);
                value - bore.origin[axis] <= edge || bore.origin[axis] + bore.dimensions[axis] - value <= edge
            }) { return None; }
    }
    let factory_head = RivetSection { z: [sheet_top, sheet_top + head_height], radius: [head_radius; 2] };
    let shank = RivetSection { z: [bottom, sheet_top], radius: [shank_radius; 2] };
    let blind_upset = RivetSection { z: [bottom - upset_height, bottom], radius: [shank_radius, upset_radius] };
    let nose = RivetSection { z: [factory_head.z[1], factory_head.z[1] + nose_length], radius: [nose_radius; 2] };
    Some(BlindRivetPlan { members: [lower.id, upper.id], center: [x, y], contact_z, grip, lumen_radius: mandrel_radius, factory_head, shank, blind_upset, nose })
}

/// 🌀️ Revolves the installed sleeve through a full turn while keeping its open lumen.
pub fn installed_sleeve(kernel: &mut Brep, plan: &BlindRivetPlan<'_>) -> Result<GeometryHandle, BrepError> {
    let bottom = plan.blind_upset.z[0];
    let bearing = plan.blind_upset.z[1] - bottom;
    let face = plan.factory_head.z[0] - bottom;
    let top = plan.factory_head.z[1] - bottom;
    let inner = plan.lumen_radius;
    let [tip, upset] = plan.blind_upset.radius;
    let shank = plan.shank.radius[0];
    let head = plan.factory_head.radius[0];
    let profile = [
        [inner, 0.0, 0.0], [tip, 0.0, 0.0], [upset, 0.0, bearing],
        [shank, 0.0, bearing], [shank, 0.0, face], [head, 0.0, face],
        [head, 0.0, top], [inner, 0.0, top],
    ];
    let face = kernel.planar_face_from_points_sync(&profile)?;
    let swept = kernel.revolve_sync(&face, [0.0; 3], [0.0, 0.0, 1.0], std::f64::consts::TAU);
    kernel.dispose_sync(&face);
    let swept = swept?;
    let translated = kernel.translate_sync(&swept, [plan.center[0], plan.center[1], bottom]);
    kernel.dispose_sync(&swept);
    translated
}
