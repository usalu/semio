//! 🪚️ Neutral bounded geometry for the drill press Forstner bit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}
impl Bounds {
    /// 📏️ Checks that each axis has a finite positive extent.
    fn valid(self) -> bool {
        (0..3).all(|axis| self.min[axis].is_finite()
            && self.max[axis].is_finite()
            && self.min[axis] < self.max[axis]
            && (self.max[axis] - self.min[axis]).is_finite())
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub radius: f64,
    pub flat_depth: f64,
    pub spur_radius: f64,
    pub spur_depth: f64,
    pub clearance: f64,
    pub quill_travel: f64,
    pub projection: f64,
    pub chuck_radius: f64,
    pub chuck_height: f64,
    pub edge_web: f64,
    pub bottom_web: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Sweep {
    pub axis: [f64; 2],
    pub radius: f64,
    pub bottom: f64,
    pub top: f64,
}
impl Sweep {
    /// 🧱️ Finds closed contact with an axis-aligned fixture.
    fn intersects(self, bounds: Bounds) -> bool {
        let dx = self.axis[0] - self.axis[0].clamp(bounds.min[0], bounds.max[0]);
        let dy = self.axis[1] - self.axis[1].clamp(bounds.min[1], bounds.max[1]);
        self.bottom <= bounds.max[2] && self.top >= bounds.min[2] && dx.hypot(dy) <= self.radius
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub stock: Bounds,
    pub entry: [f64; 3],
    pub bore: Sweep,
    pub spur: Sweep,
    pub chuck: Sweep,
    pub swept: [Sweep; 3],
    pub volume: f64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid,
    TimberRequired,
    Datum,
    EdgeWeb,
    BottomWeb,
    Travel,
    ChuckClearance,
    Obstruction,
}
/// 🧮️ Certifies removal geometry and the complete fixed-spindle approach.
pub fn plan(stock: Bounds, top_datum: [f64; 3], timber: bool, p: Profile, obstacles: &[Bounds]) -> Result<Plan, Refusal> {
    let values = [p.radius, p.flat_depth, p.spur_radius, p.spur_depth, p.clearance, p.quill_travel,
        p.projection, p.chuck_radius, p.chuck_height, p.edge_web, p.bottom_web];
    if !stock.valid() || obstacles.iter().any(|b| !b.valid()) || top_datum.iter().any(|v| !v.is_finite())
        || values.iter().any(|v| !v.is_finite() || *v <= 0.0) || p.spur_radius >= p.radius {
        return Err(Refusal::Invalid);
    }
    if !timber { return Err(Refusal::TimberRequired); }
    let top = stock.max[2];
    let span = top - stock.min[2];
    if (top_datum[2] - top).abs() > 1e-8 * span { return Err(Refusal::Datum); }
    let envelope = p.radius + p.edge_web;
    if (0..2).any(|axis| top_datum[axis] - stock.min[axis] < envelope || stock.max[axis] - top_datum[axis] < envelope) {
        return Err(Refusal::EdgeWeb);
    }
    let total_depth = p.flat_depth + p.spur_depth;
    if span - total_depth < p.bottom_web { return Err(Refusal::BottomWeb); }
    let approach = p.clearance + total_depth;
    if approach > p.quill_travel { return Err(Refusal::Travel); }
    if p.projection - p.flat_depth < p.clearance { return Err(Refusal::ChuckClearance); }
    let axis = [top_datum[0], top_datum[1]];
    let floor = top - p.flat_depth;
    let point = floor - p.spur_depth;
    let chuck_bottom = floor + p.projection;
    let bore = Sweep { axis, radius: p.radius, bottom: floor, top };
    let spur = Sweep { axis, radius: p.spur_radius, bottom: point, top: floor };
    let chuck = Sweep { axis, radius: p.chuck_radius, bottom: chuck_bottom, top: chuck_bottom + p.chuck_height };
    let swept = [
        Sweep { top: top + approach, ..bore },
        Sweep { top: floor + approach, ..spur },
        Sweep { top: chuck.top + approach, ..chuck },
    ];
    let volume = std::f64::consts::PI * (p.radius * p.radius * p.flat_depth + p.spur_radius * p.spur_radius * p.spur_depth / 3.0);
    if volume <= 0.0 || !volume.is_finite() || !(point < floor && floor < top && top < chuck_bottom && chuck_bottom < chuck.top)
        || swept.iter().any(|part| !part.top.is_finite() || part.top <= part.bottom) {
        return Err(Refusal::Invalid);
    }
    if obstacles.iter().any(|fixture| swept.iter().any(|part| part.intersects(*fixture))) {
        return Err(Refusal::Obstruction);
    }
    Ok(Plan { stock, entry: top_datum, bore, spur, chuck, swept, volume })
}
