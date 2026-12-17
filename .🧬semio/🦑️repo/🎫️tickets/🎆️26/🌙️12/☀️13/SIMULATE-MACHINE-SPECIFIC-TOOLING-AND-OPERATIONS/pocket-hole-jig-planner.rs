pub type Bounds = [[f64; 3]; 2];

const EPSILON: f64 = 1e-8;

#[derive(Clone, Copy, Debug)]
pub struct PocketJig {
    pub angle: f64,
    pub pocket_radius: f64,
    pub pilot_radius: f64,
    pub shoulder_depth: f64,
    pub stop_depth: f64,
    pub web: f64,
    pub minimum_stock: f64,
    pub guide_inside: f64,
    pub guide_outside: f64,
    pub guide_near: f64,
    pub guide_length: f64,
    pub collar_radius: f64,
    pub collar_length: f64,
    pub pad_spacing: f64,
    pub pad_half_width: f64,
    pub pad_half_length: f64,
    pub pad_offset: f64,
    pub pad_height: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct AxialSegment {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub radius: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PocketJigPlan {
    pub timber: Bounds,
    pub entry: [f64; 3],
    pub axis: [f64; 3],
    pub main: AxialSegment,
    pub pilot: AxialSegment,
    pub collar: AxialSegment,
    pub parked_collar: AxialSegment,
    pub guide: AxialSegment,
    pub guide_inside: f64,
    pub pads: [Bounds; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub enum PocketJigFault {
    InvalidStock,
    InvalidTool,
    OffTop,
    ThinWeb,
    ExposedShoulder,
    BlindPilot,
    UnsupportedPads,
    Occupied,
}

fn valid_bounds([min, max]: Bounds) -> bool {
    min.into_iter().zip(max).all(|(min, max)| {
        min.is_finite() && max.is_finite() && (max - min).is_finite() && max - min > EPSILON
    })
}

fn overlaps([min, max]: Bounds, [other_min, other_max]: Bounds) -> bool {
    (0..3).all(|i| max[i].min(other_max[i]) - min[i].max(other_min[i]) > EPSILON)
}

impl AxialSegment {
    fn bounds(&self, sin: f64, cos: f64) -> Bounds {
        let reach = [self.radius, self.radius * sin, self.radius * cos];
        [
            std::array::from_fn(|i| self.from[i].min(self.to[i]) - reach[i]),
            std::array::from_fn(|i| self.from[i].max(self.to[i]) + reach[i]),
        ]
    }
}

/// 🪚 Certify a stopped stepped pilot from the board's upper face into its positive Y end.
pub fn plan_pocket_jig(
    timber: Bounds,
    entry: [f64; 3],
    jig: PocketJig,
    occupied: impl IntoIterator<Item = Bounds>,
) -> Result<PocketJigPlan, PocketJigFault> {
    use PocketJigFault::*;
    let [min, max] = timber;
    if !valid_bounds(timber) {
        return Err(InvalidStock);
    }
    let PocketJig { angle, pocket_radius, pilot_radius, shoulder_depth, stop_depth, web, minimum_stock,
        guide_inside, guide_outside, guide_near, guide_length, collar_radius, collar_length,
        pad_spacing, pad_half_width, pad_half_length, pad_offset, pad_height } = jig;
    let sizes = [angle, pocket_radius, pilot_radius, shoulder_depth, stop_depth, web,
        guide_inside, guide_outside, guide_near, guide_length, collar_radius,
        collar_length, pad_spacing, pad_half_width, pad_half_length, pad_offset, pad_height];
    if !sizes.into_iter().all(|length| length.is_finite() && length > EPSILON)
        || !(0.1..=0.6).contains(&angle) || pilot_radius >= pocket_radius
        || pocket_radius + EPSILON >= guide_inside || guide_inside >= guide_outside
        || collar_radius <= guide_inside || shoulder_depth + pilot_radius >= stop_depth
        || pad_spacing - pad_half_width <= collar_radius.max(guide_outside) + web
    {
        return Err(InvalidTool);
    }
    if !entry.into_iter().all(f64::is_finite) || (entry[2] - max[2]).abs() > EPSILON
        || !(min[0]..=max[0]).contains(&entry[0])
        || !(min[1]..=max[1]).contains(&entry[1])
    {
        return Err(OffTop);
    }
    if max[2] - min[2] + EPSILON < minimum_stock {
        return Err(ThinWeb);
    }
    let entry = [entry[0], entry[1], max[2]];
    let (sin, cos) = angle.sin_cos();
    let axis = [0.0, cos, -sin];
    let point = |distance| std::array::from_fn(|i| entry[i] + distance * axis[i]);
    let segment = |from, to, radius| AxialSegment { from: point(from), to: point(to), radius };
    let lead = pocket_radius * cos / sin + web / sin;
    let main = segment(-lead, shoulder_depth, pocket_radius);
    let pilot = segment(shoulder_depth - pilot_radius, stop_depth, pilot_radius);
    let guide = segment(-guide_near - guide_length, -guide_near, guide_outside);
    let collar = segment(-guide_near - guide_length - collar_length, -guide_near - guide_length, collar_radius);
    let stroke = stop_depth + lead;
    let collar_start = -guide_near - guide_length - collar_length;
    let parked_collar = segment(collar_start - stroke, collar_start - stroke + collar_length, collar_radius);
    let collar_sweep = segment(collar_start - stroke, collar_start + collar_length, collar_radius);
    let shaft_sweep = segment(collar_start - stroke + collar_length, shoulder_depth, pocket_radius);
    let [main_min, main_max] = main.bounds(sin, cos);
    let [pilot_min, _] = pilot.bounds(sin, cos);
    if main_min[0] < min[0] + web || main_max[0] > max[0] - web
        || main_min[1] < min[1] + web
        || main_min[2].min(pilot_min[2]) < min[2] + web
    {
        return Err(ThinWeb);
    }
    if main.to[2] + pocket_radius * cos > max[2] - web || main_max[1] > max[1] - web {
        return Err(ExposedShoulder);
    }
    if pilot.to[1] - pilot_radius * sin < max[1] + EPSILON {
        return Err(BlindPilot);
    }
    if guide.bounds(sin, cos)[0][2] < max[2] + EPSILON
        || collar.bounds(sin, cos)[0][2] < max[2] + EPSILON
    {
        return Err(InvalidTool);
    }
    let pad_y = entry[1] - pad_offset;
    let pads = [-1.0, 1.0].map(|side| {
        let x = entry[0] + side * pad_spacing;
        [[x - pad_half_width, pad_y - pad_half_length, max[2]],
         [x + pad_half_width, pad_y + pad_half_length, max[2] + pad_height]]
    });
    if pads.iter().any(|[lo, hi]| lo[0] < min[0] + web || hi[0] > max[0] - web
        || lo[1] < min[1] + web || hi[1] > max[1] - web)
    {
        return Err(UnsupportedPads);
    }
    let cutter = [main.bounds(sin, cos), pilot.bounds(sin, cos)];
    let fixture = [guide.bounds(sin, cos), collar_sweep.bounds(sin, cos), pads[0], pads[1]];
    let pieces = [cutter[0], cutter[1], fixture[0], fixture[1], shaft_sweep.bounds(sin, cos), pads[0], pads[1]];
    if pieces.iter().any(|piece| !valid_bounds(*piece)) {
        return Err(InvalidTool);
    }
    if occupied.into_iter().any(|other| !valid_bounds(other) || pieces.iter().any(|&piece| overlaps(piece, other))) {
        return Err(Occupied);
    }
    Ok(PocketJigPlan { timber, entry, axis, main, pilot, collar, parked_collar, guide, guide_inside, pads })
}
