//! 🪵️ Plans an authored wipe-on and wipe-off finishing pass over qualified timber.

pub type Bounds = [[f64; 3]; 2];

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub width: f64,
    pub depth: f64,
    pub film: f64,
    pub wipe_time: f64,
    pub cure_time: f64,
    pub surface_grit: f64,
    pub pad_width: f64,
    pub pad_length: f64,
    pub overlap: f64,
    pub head_height: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub dry: bool,
    pub dust_free: bool,
    pub ventilation: bool,
    pub support: Bounds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid,
    Material,
    Setup,
    Datum,
    Tool,
    Timing,
    Footprint,
    Support,
    Obstruction,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub surface: [[f64; 2]; 2],
    pub footprint: Bounds,
    pub stock: Bounds,
    pub lanes: Vec<Bounds>,
    pub approach: [f64; 3],
    pub retraction: [f64; 3],
    pub area: f64,
    pub maximum_oil: f64,
    pub travel: f64,
    pub volume: f64,
    pub wipe_after: f64,
    pub cure_after_wipe: f64,
}

impl Plan {
    /// 🔁 Returns wipe-off strokes in reverse order from the last application lane.
    pub fn wipe_lanes(&self) -> impl Iterator<Item = Bounds> + '_ {
        self.lanes.iter().rev().map(|[a, b]| [*b, *a])
    }
}

const PLANE_EPSILON: f64 = 1e-10;
const EDGE_CLEARANCE: f64 = 1e-6;
const LIFT: f64 = 0.04;
const MAX_LANES: f64 = 512.0;

fn has_extent([low, high]: Bounds) -> bool {
    low.into_iter().zip(high).all(|(a, b)| a.is_finite() && b.is_finite() && b > a)
}

fn touches([low, high]: Bounds, [other_low, other_high]: Bounds) -> bool {
    (0..3).all(|i| low[i] <= other_high[i] && high[i] >= other_low[i])
}

fn raised_pad([x, y, top]: [f64; 3], width: f64, length: f64, height: f64) -> Bounds {
    [[x - width / 2.0, y - length / 2.0, top],
        [x + width / 2.0, y + length / 2.0, top + LIFT + height]]
}

/// 🪣️ Certifies support, pad motion, and the interval before excess oil must be removed.
pub fn plan(
    stock: Bounds,
    timber: bool,
    datum: [f64; 3],
    settings: Settings,
    witness: Witness,
    occupied: &[Bounds],
) -> Result<Plan, Refusal> {
    let Settings { width, depth, film, wipe_time, cure_time, surface_grit, pad_width, pad_length, overlap, head_height } = settings;
    if !timber {
        return Err(Refusal::Material);
    }
    if !has_extent(stock) || !has_extent(witness.support) || occupied.iter().any(|b| !has_extent(*b))
        || !datum.into_iter().chain([width, depth, film, wipe_time, cure_time, surface_grit, pad_width, pad_length, overlap, head_height]).all(f64::is_finite)
        || !(0.000005..=0.00005).contains(&film)
    {
        return Err(Refusal::Invalid);
    }
    if !witness.dry || !witness.dust_free || !witness.ventilation {
        return Err(Refusal::Setup);
    }
    let top = stock[1][2];
    if (datum[2] - top).abs() > PLANE_EPSILON {
        return Err(Refusal::Datum);
    }
    if pad_width <= 0.0 || pad_length <= 0.0 || head_height <= 0.0 || width < pad_width
        || depth <= pad_length || overlap <= 0.0 || overlap >= pad_width
    {
        return Err(Refusal::Tool);
    }
    let count = 1.0 + ((width - pad_width) / (pad_width - overlap)).ceil();
    if count > MAX_LANES {
        return Err(Refusal::Tool);
    }
    if surface_grit.fract() != 0.0 || !(80.0..=400.0).contains(&surface_grit)
        || !(60.0..=1200.0).contains(&wipe_time) || !(14400.0..=259200.0).contains(&cure_time)
    {
        return Err(Refusal::Timing);
    }
    let [x, y, _] = datum;
    let surface = [[x - width / 2.0, y - depth / 2.0], [x + width / 2.0, y + depth / 2.0]];
    if !(0.1..=2.0).contains(&width) || !(0.1..=2.0).contains(&depth)
        || (0..2).any(|axis| surface[0][axis] - stock[0][axis] < EDGE_CLEARANCE
            || stock[1][axis] - surface[1][axis] < EDGE_CLEARANCE)
    {
        return Err(Refusal::Footprint);
    }
    let [support_low, support_high] = witness.support;
    if (support_high[2] - stock[0][2]).abs() > PLANE_EPSILON
        || (0..2).any(|axis| support_low[axis] > stock[0][axis] || support_high[axis] < stock[1][axis])
    {
        return Err(Refusal::Support);
    }
    let footprint = [
        [surface[0][0], surface[0][1], top],
        [surface[1][0], surface[1][1], top + LIFT + head_height],
    ];
    if !has_extent(footprint) {
        return Err(Refusal::Invalid);
    }
    let lane_spacing = (width - pad_width) / (count - 1.0).max(1.0);
    let initial_x = surface[0][0] + pad_width / 2.0;
    let initial_y = surface[0][1] + pad_length / 2.0;
    let final_y = surface[1][1] - pad_length / 2.0;
    let lanes: Vec<_> = (0..count as usize)
        .map(|index| {
            let x = initial_x + index as f64 * lane_spacing;
            let [a, b] = if index % 2 == 0 { [initial_y, final_y] } else { [final_y, initial_y] };
            [[x, a, top], [x, b, top]]
        })
        .collect();
    let [last_x, last_y, _] = lanes.last().ok_or(Refusal::Tool)?[1];
    let working = [footprint[0], [surface[1][0], surface[1][1], top + head_height]];
    let entry = raised_pad([initial_x, initial_y, top], pad_width, pad_length, head_height);
    let exit = raised_pad([last_x, last_y, top], pad_width, pad_length, head_height);
    if occupied.iter().any(|bounds| [working, entry, exit].into_iter().any(|sweep| touches(sweep, *bounds))) {
        return Err(Refusal::Obstruction);
    }
    let area = width * depth;
    let volume: f64 = (0..3).map(|axis| stock[1][axis] - stock[0][axis]).product();
    if !volume.is_finite() || volume <= 0.0 {
        return Err(Refusal::Invalid);
    }
    Ok(Plan {
        surface, footprint, stock, lanes,
        approach: [initial_x, initial_y, top + LIFT],
        retraction: [last_x, last_y, top + LIFT],
        area, maximum_oil: area * film,
        travel: count * (depth - pad_length) + width - pad_width,
        volume, wipe_after: wipe_time, cure_after_wipe: cure_time,
    })
}
