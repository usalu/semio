//! 🕳️ Resumable containment of a planar opening within a simple host ring.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ContainmentCheck {
    edge: usize,
    scan: usize,
    phase: u8,
    low: f64,
    high: f64,
    inside: bool,
    boundary: bool,
}

impl ContainmentCheck {
    /// 🧱️ Checks an already planar opening against its host at synchronous model and exchange boundaries.
    pub fn contains(host: &[[f64; 3]], opening: &[[f64; 3]]) -> bool {
        let normal = super::polygon_normal(host);
        if !normal.into_iter().all(f64::is_finite) || normal == [0.0; 3] {
            return false;
        }
        let axis = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap_or(0);
        let mut check = Self::default();
        loop {
            if let Some(contained) = check.step(host, opening, axis) {
                return contained;
            }
        }
    }

    /// ➡️ Advances at most one host edge while partitioning and testing one opening edge.
    pub fn step(&mut self, host: &[[f64; 3]], opening: &[[f64; 3]], axis: usize) -> Option<bool> {
        if host.len() < 3 || opening.len() < 3 || axis > 2 { return Some(false); }
        if self.edge == opening.len() { return Some(true); }
        let project = |p: [f64; 3]| [p[(axis + 1) % 3] - host[0][(axis + 1) % 3], p[(axis + 2) % 3] - host[0][(axis + 2) % 3]];
        let start = project(opening[self.edge]);
        let end = project(opening[(self.edge + 1) % opening.len()]);
        let delta = [end[0] - start[0], end[1] - start[1]];
        let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
        if !delta.into_iter().all(f64::is_finite) { return Some(false); }
        if self.scan == host.len() {
            self.scan = 0;
            if self.phase == 0 {
                self.phase = 1;
                self.inside = false;
                self.boundary = false;
            } else {
                if !self.inside && !self.boundary { return Some(false); }
                self.low = self.high;
                if self.low >= 1.0 {
                    self.edge += 1;
                    self.low = 0.0;
                }
                self.high = 1.0;
                self.phase = 0;
            }
            return None;
        }
        let a = project(host[self.scan]);
        let b = project(host[(self.scan + 1) % host.len()]);
        self.scan += 1;
        if !a.into_iter().chain(b).chain(start).chain(end).all(f64::is_finite) { return Some(false); }
        if self.phase == 0 {
            if self.high == 0.0 { self.high = 1.0; }
            let edge = [b[0] - a[0], b[1] - a[1]];
            let offset = [a[0] - start[0], a[1] - start[1]];
            let denominator = cross(delta, edge);
            if !edge.into_iter().chain(offset).all(f64::is_finite) || !denominator.is_finite() { return Some(false); }
            let mut consider = |t: f64| { if t.is_finite() && t > self.low && t < self.high { self.high = t; } };
            let offset_delta = cross(offset, delta);
            if !offset_delta.is_finite() { return Some(false); }
            if denominator != 0.0 {
                let t = cross(offset, edge) / denominator;
                let u = offset_delta / denominator;
                if !t.is_finite() || !u.is_finite() { return Some(false); }
                if (0.0..=1.0).contains(&u) { consider(t); }
            } else if offset_delta == 0.0 {
                let length = delta[0] * delta[0] + delta[1] * delta[1];
                if !length.is_finite() || length == 0.0 { return Some(false); }
                consider((offset[0] * delta[0] + offset[1] * delta[1]) / length);
                consider(((b[0] - start[0]) * delta[0] + (b[1] - start[1]) * delta[1]) / length);
            }
        } else {
            let t = self.low + (self.high - self.low) * 0.5;
            let point = [start[0] + delta[0] * t, start[1] + delta[1] * t];
            let left = (a[0] - point[0]) * (b[1] - point[1]);
            let right = (a[1] - point[1]) * (b[0] - point[0]);
            if !left.is_finite() || !right.is_finite() { return Some(false); }
            if side(a, b, point).is_none() && (0..2).all(|i| point[i] >= a[i].min(b[i]) && point[i] <= a[i].max(b[i])) { self.boundary = true; }
            if (a[1] > point[1]) != (b[1] > point[1]) {
                let crossing = (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
                if !crossing.is_finite() { return Some(false); }
                if point[0] < crossing { self.inside = !self.inside; }
            }
        }
        None
    }
}

fn side(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<bool> {
    let left = (a[0] - c[0]) * (b[1] - c[1]);
    let right = (a[1] - c[1]) * (b[0] - c[0]);
    let determinant = left - right;
    let magnitude = left.abs() + right.abs();
    (determinant.is_finite() && magnitude.is_finite() && magnitude >= f64::MIN_POSITIVE
        && determinant.abs() > (3.0 + 16.0 * f64::EPSILON) * f64::EPSILON * magnitude).then_some(determinant > 0.0)
}

#[cfg(test)]
#[test]
fn containment_fixture_is_resumable() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧪️sim/🧪️tests/🧫️fixtures/window-containment.json")).unwrap();
    let ring = |row: &serde_json::Value| row.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), 0.0]).collect::<Vec<_>>();
    for case in law["cases"].as_array().unwrap() {
        let host = ring(&case["host"]);
        let opening = ring(&case["window"]);
        let mut check = ContainmentCheck::default();
        let mut result = None;
        for turn in 0..100_000 {
            if let Some(value) = check.step(&host, &opening, 2) { result = Some(value); break; }
            if turn == 10 { check = serde_json::from_str(&serde_json::to_string(&check).unwrap()).unwrap(); }
        }
        assert_eq!(result, case["contained"].as_bool(), "{}", case["id"]);
    }
}
