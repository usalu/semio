//! 🚚️ Fatigue load model 3 (EN 1991-2, 4.6.4) on the line model of one girder: the extreme moments and shear forces of the designed span while the vehicle crosses the whole beam, and the damage equivalence factors λ (EN 1994-2, 6.8) that turn their range into one at 2·10⁶ cycles.

use super::continuous::Layout;
use super::registry_rows::{value, values, DAMAGE_EQUIVALENCE};
use super::{within, SpanPosition};
use semio_s_plugin_norm_compliance::ndp_common;

const EPS: f64 = 1e-9;
/// 📍️ Sections of the designed span the ranges are kept for.
const SECTIONS: usize = 20;
/// 🚚️ Positions of the vehicle on its way over the beam, beside the ones with an axle at the section or at the far end of the beam.
const POSITIONS: usize = 200;

/// 🔖️ Registry rows of the vehicle.
pub const VEHICLE_NDPS: [&str; 4] = ["ndp.en1991.2.fatigue-flm3-axle", "ndp.en1991.2.fatigue-flm3-spacing-1", "ndp.en1991.2.fatigue-flm3-spacing-2", "ndp.en1991.2.fatigue-flm3-spacing-3"];

/// 🚚️ Four equal axles and their distances behind the first one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vehicle {
    pub axle_n: f64,
    pub offsets_m: [f64; 4],
}

impl Vehicle {
    /// 🚚️ The vehicle of the registry rows [`VEHICLE_NDPS`].
    pub fn model_3() -> Self {
        let [axle_n, first, second, third] = VEHICLE_NDPS.map(ndp_common);
        Self { axle_n, offsets_m: [0.0, first, first + second, first + second + third] }
    }

    /// 📏️ Distance of the last axle from the first one.
    pub fn length_m(&self) -> f64 {
        self.offsets_m[3]
    }
}

/// 📊️ Extreme moment and shear force of one section of the designed span during a crossing, sagging positive; the unloaded beam counts with 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extremes {
    pub x_m: f64,
    pub m_min_nm: f64,
    pub m_max_nm: f64,
    pub v_min_n: f64,
    pub v_max_n: f64,
    pub near_support: bool,
}

/// 📐️ Moments at both ends of the designed span under a unit force at `a` of span `loaded`: the three-moment equations of at most three spans of equal stiffness.
fn end_moments(lengths: &[f64], own: usize, loaded: usize, a: f64) -> (f64, f64) {
    let l = lengths[loaded];
    let b = l - a;
    let term = |support: usize| {
        if loaded + 1 == support {
            a * (l * l - a * a) / l
        } else if loaded == support {
            b * (l * l - b * b) / l
        } else {
            0.0
        }
    };
    let solved = match lengths {
        [first, second] => [0.0, -term(1) / (2.0 * (first + second)), 0.0, 0.0],
        [first, second, third] => {
            let (p, q, r) = (2.0 * (first + second), *second, 2.0 * (second + third));
            let determinant = p * r - q * q;
            [0.0, (q * term(2) - r * term(1)) / determinant, (q * term(1) - p * term(2)) / determinant, 0.0]
        }
        _ => [0.0; 4],
    };
    (solved[own], solved[own + 1])
}

/// 📐️ Moment and shear force at `s` of the designed span under a unit force at the beam position `x`.
fn unit_effect(layout: &Layout, s: f64, x: f64) -> (f64, f64) {
    if x < 0.0 || x > layout.total() {
        return (0.0, 0.0);
    }
    let (loaded, a) = layout.locate(x);
    if layout.cantilever {
        return if loaded == layout.own && a > s { (s - a, 1.0) } else { (0.0, 0.0) };
    }
    let l = layout.lengths[layout.own];
    let (m, v) = if loaded != layout.own {
        (0.0, 0.0)
    } else if s < a {
        ((l - a) * s / l, (l - a) / l)
    } else {
        (a * (l - s) / l, -a / l)
    };
    let (left, right) = end_moments(&layout.lengths, layout.own, loaded, a);
    (m + left + (right - left) * s / l, v + (right - left) / l)
}

/// 🚚️ The [`Extremes`] of the designed span while `vehicle` crosses the beam; empty without a span.
pub fn crossing(position: SpanPosition, span_m: f64, adjacent_m: f64, vehicle: &Vehicle) -> Vec<Extremes> {
    let layout = Layout::of(position, span_m, adjacent_m);
    if layout.lengths.iter().any(|l| !l.is_finite() || *l <= EPS) {
        return Vec::new();
    }
    let (origin, way) = (layout.origin(layout.own), layout.total() + vehicle.length_m());
    let zone = value(DAMAGE_EQUIVALENCE, "zone");
    let (left, right) = (layout.own > 0, layout.own + 1 < layout.lengths.len());
    (0..=SECTIONS)
        .map(|k| {
            let s = span_m * k as f64 / SECTIONS as f64;
            let near_support = left && s <= zone * span_m || right && s >= (1.0 - zone) * span_m;
            let at_section = vehicle.offsets_m.iter().flat_map(|offset| [-1.0, 1.0].map(|side| origin + s + offset + side * EPS * span_m));
            (0..=POSITIONS).map(|step| way * step as f64 / POSITIONS as f64).chain(at_section).chain(vehicle.offsets_m.map(|offset| layout.total() + offset - EPS * span_m)).fold(Extremes { x_m: s, near_support, ..Extremes::default() }, |found, front| {
                let (m, v) = vehicle.offsets_m.iter().map(|offset| unit_effect(&layout, s, front - offset)).fold((0.0, 0.0), |sum, one| (sum.0 + vehicle.axle_n * one.0, sum.1 + vehicle.axle_n * one.1));
                Extremes { m_min_nm: found.m_min_nm.min(m), m_max_nm: found.m_max_nm.max(m), v_min_n: found.v_min_n.min(v), v_max_n: found.v_max_n.max(v), ..found }
            })
        })
        .collect()
}

/// 📈️ Range of the shear force at `x` of the designed span, linear between the sections.
pub fn shear_range_n(sections: &[Extremes], x_m: f64) -> f64 {
    let range = |e: &Extremes| e.v_max_n - e.v_min_n;
    match sections.windows(2).find(|w| x_m <= w[1].x_m) {
        Some(w) => range(&w[0]) + (range(&w[1]) - range(&w[0])) * within((x_m - w[0].x_m) / (w[1].x_m - w[0].x_m).max(EPS), 0.0, 1.0),
        None => sections.last().map_or(0.0, range),
    }
}

/// 📏️ Spans the factor λ₁ is given for [m].
pub fn factor_spans_m() -> [f64; 2] {
    values(DAMAGE_EQUIVALENCE, "span")
}

fn traffic(crossings: f64, lanes: usize) -> f64 {
    crossings.max(1.0) / (value(DAMAGE_EQUIVALENCE, "crossings") * 1e6) * lanes.max(1) as f64
}

/// 🔁️ λ = λ₁·λ₂·λ₃·λ₄ ≤ λ_max of structural steel in road bridges for `crossings` lorries of the weight of the vehicle on each of `lanes` equal lanes; the span counts within [`factor_spans_m`].
pub fn steel_factor(near_support: bool, span_m: f64, crossings: f64, lanes: usize) -> f64 {
    let of = |name: &str| value(DAMAGE_EQUIVALENCE, name);
    let pair = |name: &str| -> [f64; 2] { values(DAMAGE_EQUIVALENCE, name) };
    let [shortest, longest] = factor_spans_m();
    let l = within(span_m, shortest, longest);
    let between = |from: f64, to: f64, low: f64, high: f64| low + (high - low) * (l - from) / (to - from);
    let (first, most) = if near_support {
        let ([start, middle, end], [low, high], turn): ([f64; 3], _, _) = (values(DAMAGE_EQUIVALENCE, "support"), pair("support-limit"), of("support-turn"));
        if l < turn { (between(shortest, turn, start, middle), low) } else { (between(turn, longest, middle, end), between(turn, longest, low, high)) }
    } else {
        let ([start, end], [high, low]) = (pair("midspan"), pair("midspan-limit"));
        (between(shortest, longest, start, end), between(shortest, of("midspan-limit-span"), high, low).max(low))
    };
    (first * traffic(crossings, lanes).powf(1.0 / of("steel-slope"))).min(most)
}

/// 🔩️ λ_v = λ_v,1·λ_v,2·λ_v,3·λ_v,4 of headed studs.
pub fn stud_factor(crossings: f64, lanes: usize) -> f64 {
    let of = |name: &str| value(DAMAGE_EQUIVALENCE, name);
    of("stud") * traffic(crossings, lanes).powf(1.0 / of("stud-slope"))
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
