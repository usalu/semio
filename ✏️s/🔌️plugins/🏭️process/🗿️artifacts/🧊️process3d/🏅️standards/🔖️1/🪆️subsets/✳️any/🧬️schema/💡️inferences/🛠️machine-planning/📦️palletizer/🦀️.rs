pub type Bounds = [[f64; 3]; 2];

const CONTACT: f64 = 1e-8;

#[derive(Clone, Copy, Debug)]
pub struct Palletizer {
    pub reach: Bounds,
    pub lift_z: f64,
    pub max_opening: f64,
    pub jaw_thickness: f64,
    pub jaw_length: f64,
    pub jaw_elevation: f64,
    pub jaw_height: f64,
    pub release_gap: f64,
    pub head_half: [f64; 2],
    pub head_height: f64,
    pub head_clearance: f64,
    pub maximum_mass: f64,
    pub maximum_stack: f64,
    pub clearance: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct RouteLeg {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub carried: bool,
    pub open: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PalletizerPlan {
    pub destination: Bounds,
    pub legs: [RouteLeg; 5],
    pub pick_jaws: [Bounds; 2],
    pub release_jaws: [Bounds; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PalletizerFault {
    InvalidSetup,
    UnsupportedLayer,
    Overweight,
    GripLimit,
    Unreachable,
    Obstructed,
}

fn positive(v: f64) -> bool { v.is_finite() && v > CONTACT }

fn valid([min, max]: Bounds) -> bool {
    min.into_iter().zip(max).all(|(min, max)| min.is_finite() && max.is_finite() && positive(max - min))
}

fn covers(parent: Bounds, child: Bounds, axes: impl IntoIterator<Item = usize>) -> bool {
    axes.into_iter().all(|i| parent[0][i] - CONTACT <= child[0][i] && child[1][i] <= parent[1][i] + CONTACT)
}

fn overlap(left: Bounds, right: Bounds) -> bool {
    (0..3).all(|i| left[1][i].min(right[1][i]) - left[0][i].max(right[0][i]) > CONTACT)
}

fn merge(left: Bounds, right: Bounds) -> Bounds {
    [std::array::from_fn(|i| left[0][i].min(right[0][i])),
     std::array::from_fn(|i| left[1][i].max(right[1][i]))]
}

fn halo([min, max]: Bounds, clearance: f64) -> Bounds {
    [min.map(|v| v - clearance), max.map(|v| v + clearance)]
}

fn placed(center: [f64; 3], half: [f64; 2], height: f64) -> Bounds {
    let [x, y, z] = center;
    [[x - half[0], y - half[1], z], [x + half[0], y + half[1], z + height]]
}

impl Palletizer {
    fn bodies(self, center: [f64; 3], half: [f64; 2], height: f64, open: bool) -> [Bounds; 3] {
        let [x, y, z] = center;
        let spacing = half[0] + if open { self.release_gap } else { 0.0 };
        let depth = self.jaw_length * 0.5;
        let jaw_half = self.jaw_thickness * 0.5;
        let mid = z + self.jaw_elevation;
        [
            placed([x - spacing - jaw_half, y, mid], [jaw_half, depth], self.jaw_height),
            placed([x + spacing + jaw_half, y, mid], [jaw_half, depth], self.jaw_height),
            placed([x, y, z + height + self.head_clearance], self.head_half, self.head_height),
        ]
    }
}

/// 🧤 Proves the complete pick, carry, set-down and release route of an aligned layer.
pub fn plan_palletizing_layer(
    machine: Palletizer,
    source: Bounds,
    pickup_bed: Bounds,
    pallet: Bounds,
    destination_xy: [f64; 2],
    mass: f64,
    occupied: impl IntoIterator<Item = Bounds>,
) -> Result<PalletizerPlan, PalletizerFault> {
    use PalletizerFault::*;
    let dimensions = [machine.max_opening, machine.jaw_thickness, machine.jaw_length,
        machine.jaw_elevation, machine.jaw_height, machine.release_gap, machine.head_half[0],
        machine.head_half[1], machine.head_height, machine.head_clearance, machine.maximum_mass,
        machine.maximum_stack, machine.clearance];
    if ![source, pickup_bed, pallet, machine.reach].into_iter().all(valid)
        || !dimensions.into_iter().all(positive) || !machine.lift_z.is_finite()
        || !destination_xy.into_iter().all(f64::is_finite) || !positive(mass)
        || overlap(pickup_bed, pallet) || overlap(source, pallet)
    {
        return Err(InvalidSetup);
    }
    if mass > machine.maximum_mass { return Err(Overweight); }
    let [lo, hi] = source;
    let [dx, dy, height] = std::array::from_fn(|i| hi[i] - lo[i]);
    let half = [dx * 0.5, dy * 0.5];
    let start = [lo[0] + half[0], lo[1] + half[1], lo[2]];
    let goal = [destination_xy[0], destination_xy[1], pallet[1][2]];
    let destination = placed(goal, half, height);
    if (pickup_bed[1][2] - start[2]).abs() > CONTACT || !covers(pickup_bed, source, 0..2)
        || !covers(pallet, destination, 0..2) || !valid(destination)
    {
        return Err(UnsupportedLayer);
    }
    if dx + 2.0 * machine.release_gap > machine.max_opening || machine.jaw_length > dy
        || machine.jaw_elevation + machine.jaw_height > height
    {
        return Err(GripLimit);
    }
    if (goal[2] - pallet[0][2]) + height > machine.maximum_stack
        || machine.lift_z <= start[2].max(goal[2]) + machine.clearance
    {
        return Err(Unreachable);
    }
    let lifted_source = [start[0], start[1], machine.lift_z];
    let lifted_goal = [goal[0], goal[1], machine.lift_z];
    let legs = [
        RouteLeg { from: lifted_source, to: start, carried: false, open: true },
        RouteLeg { from: start, to: lifted_source, carried: true, open: false },
        RouteLeg { from: lifted_source, to: lifted_goal, carried: true, open: false },
        RouteLeg { from: lifted_goal, to: goal, carried: true, open: false },
        RouteLeg { from: goal, to: lifted_goal, carried: false, open: true },
    ];
    let [pick_left, pick_right, _] = machine.bodies(start, half, height, false);
    let [released_left, released_right, _] = machine.bodies(goal, half, height, true);
    let [pick_open_left, pick_open_right, _] = machine.bodies(start, half, height, true);
    let [release_closed_left, release_closed_right, _] = machine.bodies(goal, half, height, false);
    let mut swept = vec![
        merge(pick_left, pick_open_left), merge(pick_right, pick_open_right),
        merge(release_closed_left, released_left), merge(release_closed_right, released_right),
    ];
    for leg in legs {
        let start_bodies = machine.bodies(leg.from, half, height, leg.open);
        let end_bodies = machine.bodies(leg.to, half, height, leg.open);
        for (start, end) in start_bodies.into_iter().zip(end_bodies) {
            swept.push(merge(start, end));
        }
        if leg.carried { swept.push(merge(placed(leg.from, half, height), placed(leg.to, half, height))); }
    }
    if swept.iter().any(|&part| !valid(part) || !covers(machine.reach, part, 0..3)) {
        return Err(Unreachable);
    }
    if swept.iter().any(|&part| overlap(part, pickup_bed) || overlap(part, pallet))
        || occupied.into_iter().any(|other| !valid(other) || swept.iter().any(|&part| overlap(halo(part, machine.clearance), other)))
    {
        return Err(Obstructed);
    }
    Ok(PalletizerPlan { destination, legs, pick_jaws: [pick_left, pick_right], release_jaws: [released_left, released_right] })
}
