//! 🎨️ Plans spray fan motion and an authored thin film inside a witnessed masking fixture.

pub type Bounds = [[f64; 3]; 2];

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub width: f64,
    pub depth: f64,
    pub film: f64,
    pub recoat_time: f64,
    pub surface_grit: f64,
    pub booth_width: f64,
    pub booth_depth: f64,
    pub standoff: f64,
    pub fan_angle: f64,
    pub fan_depth: f64,
    pub overlap: f64,
    pub body_size: [f64; 3],
    pub cup_size: [f64; 3],
    pub gun_speed: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub ventilated: bool,
    pub mask_confirmed: bool,
    pub surface_clean: bool,
    pub support: Bounds,
    pub prior_coat_overlaps: bool,
    pub seconds_since_prior_coat: f64,
    pub booth: Bounds,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub stock: Bounds,
    pub film_bounds: Bounds,
    pub mask_bounds: Bounds,
    pub gun_lanes: Vec<Bounds>,
    pub gun_sweep: Bounds,
    pub cup_sweep: Bounds,
    pub area: f64,
    pub film_volume: f64,
    pub fan_width: f64,
    pub active_seconds: f64,
    pub recoat_after: f64,
}

fn positive(v: f64) -> bool { v.is_finite() && v > 0.0 }

fn has_extent([a, b]: Bounds) -> bool {
    a.into_iter().zip(b).all(|(a, b)| a.is_finite() && b.is_finite() && b > a)
}

fn contains([a, b]: Bounds, [c, d]: Bounds) -> bool {
    (0..3).all(|i| a[i] <= c[i] && b[i] >= d[i])
}

fn intersects([a, b]: Bounds, [c, d]: Bounds) -> bool {
    (0..3).all(|i| a[i] <= d[i] && b[i] >= c[i])
}

fn hardware_sweep(min: [f64; 2], max: [f64; 2], base: f64, size: [f64; 3]) -> Bounds {
    [[min[0] - size[0] / 2.0, min[1] - size[1] / 2.0, base],
      [max[0] + size[0] / 2.0, max[1] + size[1] / 2.0, base + size[2]]]
}

/// 🧯️ Checks the vented booth, masks, actual workholding, and the previous-coat interval.
pub fn plan(stock: Bounds, timber: bool, datum: [f64; 3], m: Settings, setup: Setup, occupied: &[Bounds]) -> Result<Plan, &'static str> {
    if !timber { return Err("Material"); }
    if !has_extent(stock) || !has_extent(setup.booth) || !has_extent(setup.support)
        || occupied.iter().any(|b| !has_extent(*b))
        || !datum.into_iter().all(f64::is_finite) {
        return Err("Invalid");
    }
    if !setup.ventilated || !setup.mask_confirmed || !setup.surface_clean { return Err("Setup"); }
    if !(0.1..=2.0).contains(&m.width) || !(0.1..=2.0).contains(&m.depth)
        || !(0.00002..=0.00025).contains(&m.film) || !(1800.0..=86400.0).contains(&m.recoat_time)
        || !(100.0..=400.0).contains(&m.surface_grit) || m.surface_grit.fract() != 0.0 {
        return Err("Settings");
    }
    if setup.prior_coat_overlaps && (!setup.seconds_since_prior_coat.is_finite() || setup.seconds_since_prior_coat < m.recoat_time) {
        return Err("Recoat");
    }
    let top = stock[1][2];
    let [_, _, z] = datum;
    if (z - top).abs() > 1e-10 { return Err("Datum"); }
    if !(0.0 < m.fan_angle && m.fan_angle < std::f64::consts::PI)
        || ![m.standoff, m.fan_depth, m.overlap, m.gun_speed]
            .into_iter().chain(m.body_size).chain(m.cup_size).all(positive) { return Err("Tool"); }
    let fan_width = 2.0 * m.standoff * (m.fan_angle / 2.0).tan();
    if !positive(fan_width) || m.overlap >= fan_width { return Err("Tool"); }
    if m.width < fan_width { return Err("Footprint"); }
    let lane_count = 1.0 + ((m.width - fan_width) / (fan_width - m.overlap)).ceil();
    if lane_count > 512.0 { return Err("Tool"); }
    let film_bounds = film_footprint(datum, top, m);
    let mask_bounds = [[film_bounds[0][0], film_bounds[0][1] - m.fan_depth, top],
        [film_bounds[1][0], film_bounds[1][1] + m.fan_depth, top]];
    if (0..2).any(|axis| mask_bounds[0][axis] - stock[0][axis] < 1e-6
        || stock[1][axis] - mask_bounds[1][axis] < 1e-6) { return Err("Footprint"); }
    if (setup.support[1][2] - stock[0][2]).abs() > 1e-10
        || (0..2).any(|i| setup.support[0][i] > stock[0][i] || setup.support[1][i] < stock[1][i]) {
        return Err("Support");
    }
    let nozzle = top + m.standoff;
    let min = [film_bounds[0][0] + fan_width / 2.0, film_bounds[0][1] - m.fan_depth / 2.0];
    let max = [film_bounds[1][0] - fan_width / 2.0, film_bounds[1][1] + m.fan_depth / 2.0];
    let gun_sweep = hardware_sweep(min, max, nozzle, m.body_size);
    let cup_sweep = hardware_sweep(min, max, nozzle + m.body_size[2], m.cup_size);
    let spray_sweep = [mask_bounds[0], [mask_bounds[1][0], mask_bounds[1][1], nozzle]];
    if ![m.booth_width,m.booth_depth].into_iter().all(positive)
        || setup.booth[1][0] - setup.booth[0][0] > m.booth_width + 1e-10
        || setup.booth[1][1] - setup.booth[0][1] > m.booth_depth + 1e-10
        || [stock, gun_sweep, cup_sweep, spray_sweep].into_iter().any(|b| !contains(setup.booth,b)) {
        return Err("Booth");
    }
    if occupied.iter().any(|o| [gun_sweep, cup_sweep, spray_sweep].into_iter().any(|b| intersects(b,*o))) {
        return Err("Obstruction");
    }
    let step = (m.width - fan_width) / (lane_count - 1.0).max(1.0);
    let gun_lanes = (0..lane_count as usize).map(|i| {
        let x = min[0] + step * i as f64;
        let [a,b] = if i % 2 == 0 { [min[1], max[1]] } else { [max[1], min[1]] };
        [[x,a,nozzle],[x,b,nozzle]]
    }).collect();
    let area = m.width * m.depth;
    Ok(Plan { stock, film_bounds, mask_bounds, gun_lanes, gun_sweep, cup_sweep, area, film_volume: area * m.film,
        fan_width, active_seconds: lane_count * (m.depth + m.fan_depth) / m.gun_speed, recoat_after: m.recoat_time })
}

/// 🖼️ Projects the dry-film rectangle onto the certified top plane.
pub fn film_footprint([x,y,_]:[f64;3], top:f64, m:Settings)->Bounds {
    [[x-m.width/2.0,y-m.depth/2.0,top],[x+m.width/2.0,y+m.depth/2.0,top+m.film]]
}

/// 💧️ Keeps the modeled film and its authored wait interval on the retained timber.
#[derive(Clone, Debug)]
pub struct SprayCoverage {
    pub film_bounds: Bounds,
    pub area: f64,
    pub film_volume: f64,
    pub recoat_after: f64,
}

impl SprayCoverage {
    /// 🚚️ Carries dry-film evidence with a translated timber member.
    pub fn translated(&self,offset:[f64;3])->Self {
        let mut moved=self.clone();
        for corner in &mut moved.film_bounds {
            for (coordinate, delta) in corner.iter_mut().zip(offset) { *coordinate+=delta; }
        }
        moved
    }
}

/// ⏳️ Checks the strongest required wait from earlier overlapping coats on the same top.
pub fn recoat_allowed([lo,hi]:Bounds,elapsed:f64,prior:&[SprayCoverage])->Result<(),&'static str>{
    if !elapsed.is_finite() || elapsed<0.0 { return Err("Recoat"); }
    for earlier in prior {
        let [a,b]=earlier.film_bounds;
        if (lo[2]-a[2]).abs()<=1e-10
            && (0..2).all(|axis| lo[axis]<b[axis]&&hi[axis]>a[axis])
            && elapsed<earlier.recoat_after {
            return Err("Recoat");
        }
    }
    Ok(())
}
