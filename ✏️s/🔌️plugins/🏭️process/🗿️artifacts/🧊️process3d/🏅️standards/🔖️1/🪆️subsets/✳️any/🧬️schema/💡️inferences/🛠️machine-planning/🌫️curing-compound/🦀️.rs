//! 🌫️ A metered fan pass applies membrane state to a fresh concrete top face.

pub type Bounds = [[f64; 3]; 2];
pub type Patch = [[f64; 2]; 2];

#[derive(Clone, Copy, Debug)]
pub struct Sprayer {
    pub width: f64,
    pub length: f64,
    pub film: f64,
    pub delay: f64,
    pub standoff: f64,
    pub fan: f64,
    pub flow: f64,
    pub speed: f64,
    pub efficiency: f64,
    pub nozzle_radius: f64,
    pub chassis_size: [f64; 3],
    pub traverse: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid, Material, Surface, Timing, Datum, Fan, Dose, Travel, Coverage, Obstruction, Overlap,
}

#[derive(Clone, Copy, Debug)]
pub struct SprayPlan {
    pub stock: Bounds,
    pub footprint: Patch,
    pub start: [f64; 3],
    pub finish: [f64; 3],
    pub spray_envelope: Bounds,
    pub equipment_envelope: Bounds,
    pub duration: f64,
    pub applied_film: f64,
    pub wet_volume: f64,
    pub liquid_draw: f64,
}

fn valid<const N: usize>([low, high]: [[f64; N]; 2]) -> bool {
    low.into_iter().zip(high).all(|(a, b)| a.is_finite() && b.is_finite() && b > a && (b - a).is_finite())
}

fn contact([low, high]: Bounds, [other_low, other_high]: Bounds) -> bool {
    (0..3).all(|i| low[i] <= other_high[i] && high[i] >= other_low[i])
}

/// 💧 Certifies the observed surface, travel, delivered film and absence of blocked or treated area.
pub fn plan_spray(
    stock: Bounds,
    start: [f64; 3],
    fresh: bool,
    observed_ready: bool,
    unit: Sprayer,
    occupied: &[Bounds],
    coated: &[Patch],
) -> Result<SprayPlan, Refusal> {
    let epsilon = 1e-8;
    if !valid(stock) || !start.into_iter().all(f64::is_finite)
        || occupied.iter().any(|bounds| !valid(*bounds)) || coated.iter().any(|patch| !valid(*patch))
        || ![unit.width, unit.length, unit.film, unit.standoff, unit.fan, unit.flow, unit.speed, unit.efficiency, unit.nozzle_radius, unit.traverse]
            .into_iter().chain(unit.chassis_size).all(|value| value.is_finite() && value > 0.0)
        || !unit.delay.is_finite() || unit.efficiency > 1.0 || unit.fan >= std::f64::consts::PI {
        return Err(Refusal::Invalid);
    }
    if !fresh { return Err(Refusal::Material); }
    if !observed_ready { return Err(Refusal::Surface); }
    if !(600.0..=7200.0).contains(&unit.delay) { return Err(Refusal::Timing); }

    let [minimum, maximum] = stock;
    let [x, y, datum] = start;
    let top = maximum[2];
    if (datum - top).abs() > epsilon { return Err(Refusal::Datum); }
    let width = 2.0 * unit.standoff * (unit.fan * 0.5).tan();
    if !width.is_finite() || (width - unit.width).abs() > epsilon { return Err(Refusal::Fan); }
    let duration = unit.length / unit.speed;
    let liquid_draw = unit.flow * duration;
    let wet_volume = unit.efficiency * liquid_draw;
    let applied_film = wet_volume / (width * unit.length);
    if ![duration, liquid_draw, wet_volume, applied_film].into_iter().all(f64::is_finite)
        || (applied_film - unit.film).abs() > 0.05 * unit.film {
        return Err(Refusal::Dose);
    }
    if unit.length > unit.traverse { return Err(Refusal::Travel); }
    let end = y + unit.length;
    let half = width * 0.5;
    let footprint = [[x - half, y], [x + half, end]];
    if !valid(footprint) || (0..2).any(|axis| footprint[0][axis] < minimum[axis] - epsilon || footprint[1][axis] > maximum[axis] + epsilon) {
        return Err(Refusal::Coverage);
    }
    let nozzle = top + unit.standoff;
    let [body_width, body_length, body_height] = unit.chassis_size;
    let head_x = unit.nozzle_radius.max(body_width * 0.5);
    let head_y = unit.nozzle_radius.max(body_length * 0.5);
    let spray_envelope = [[x - half, y, top], [x + half, end, nozzle]];
    let equipment_envelope = [[x - head_x, y - head_y, nozzle - unit.nozzle_radius],
        [x + head_x, end + head_y, nozzle + body_height.max(unit.nozzle_radius)]];
    if !valid(spray_envelope) || !valid(equipment_envelope) { return Err(Refusal::Fan); }
    if occupied.iter().any(|bounds| contact(*bounds, spray_envelope) || contact(*bounds, equipment_envelope)) {
        return Err(Refusal::Obstruction);
    }
    if coated.iter().any(|[low, high]| (0..2).all(|axis| {
        high[axis].min(footprint[1][axis]) - low[axis].max(footprint[0][axis]) > epsilon
    })) {
        return Err(Refusal::Overlap);
    }
    Ok(SprayPlan {
        stock, footprint, start: [x, y, nozzle], finish: [x, end, nozzle], spray_envelope, equipment_envelope,
        duration, applied_film, wet_volume, liquid_draw,
    })
}

use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};

#[derive(Clone, Copy, Debug)]
pub struct MembraneCoat {
    pub footprint: Patch,
    pub top_z: f64,
    pub application_delay: f64,
    pub wet_volume: f64,
    pub film: f64,
}

impl MembraneCoat {
    /// 🚚️ Moves a preserved coating along with its certified member.
    pub fn translated(mut self, offset: [f64; 3]) -> Self {
        for point in &mut self.footprint {
            point[0] += offset[0];
            point[1] += offset[1];
        }
        self.top_z += offset[2];
        self
    }
}

/// 🧴️ Resolves the installed measure against certified stock, existing film and live obstructions.
pub fn certified_spray(
    stock: Option<(StockMaterial, Bounds)>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = Bounds>,
    existing: &[MembraneCoat],
) -> Result<SprayPlan, &'static str> {
    let Some((StockMaterial::FreshConcrete, bounds)) = stock else { return Err("curing compound requires certified fresh concrete"); };
    let ProcessMeasure::CuringCompoundSpray {
        width, length, film, delay, standoff, fan, flow, speed, efficiency, nozzle_radius, chassis_size,
        traverse, datum, surface_ready,
    } = measure else { return Err("expected curing compound spray"); };
    let unit = Sprayer {
        width: *width, length: *length, film: *film, delay: *delay, standoff: *standoff, fan: *fan, flow: *flow,
        speed: *speed, efficiency: *efficiency, nozzle_radius: *nozzle_radius, chassis_size: *chassis_size, traverse: *traverse,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    let coated: Vec<_> = existing.iter().map(|coat| coat.footprint).collect();
    plan_spray(bounds, *datum, true, *surface_ready, unit, &occupied, &coated).map_err(|refusal| match refusal {
        Refusal::Invalid | Refusal::Fan | Refusal::Dose => "curing compound nozzle or dose is outside calibration",
        Refusal::Material | Refusal::Surface | Refusal::Timing => "fresh concrete surface or application delay is not ready",
        Refusal::Coverage | Refusal::Datum | Refusal::Travel => "curing compound feed does not fit the selected top face",
        Refusal::Obstruction | Refusal::Overlap => "curing compound path has an obstruction or overlaps existing membrane",
    })
}
