//! 🪟️ Host-local envelope for exterior projection shades around an aperture.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

const PLANE_TOLERANCE_M: f64 = 0.001;
const MINIMUM_EDGE_M: f64 = 1e-9;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ApertureProjection {
    origin: [f64; 3],
    normal: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    bounds: Option<[f64; 4]>,
}

impl ApertureProjection {
    /// 🧭️ Starts the aperture envelope in the plane of the host and sets vertical relative to the building.
    pub fn new(normal: [f64; 3], origin: [f64; 3]) -> Option<Self> {
        let normal = super::normalize(normal);
        if !normal.iter().chain(&origin).all(|value| value.is_finite()) || normal == [0.0; 3] {
            return None;
        }
        let [nx, ny, nz] = normal;
        let sideways = nx.hypot(ny);
        let right = if sideways == 0.0 { [1.0, 0.0, 0.0] } else { [-ny / sideways, nx / sideways, 0.0] };
        let up = [-nz * right[1], nz * right[0], nx * right[1] - ny * right[0]];
        Some(Self { origin, normal, right, up, bounds: None })
    }

    /// 📍️ Admits one original aperture vertex and advances the extents only when it is on the host plane.
    pub fn include(&mut self, vertex: [f64; 3]) -> bool {
        let delta: [f64; 3] = std::array::from_fn(|axis| vertex[axis] - self.origin[axis]);
        let coordinate = |direction: [f64; 3]| delta.into_iter().zip(direction).map(|(value, axis)| value * axis).sum::<f64>();
        let (u, v, deviation) = (coordinate(self.right), coordinate(self.up), coordinate(self.normal));
        if !u.is_finite() || !v.is_finite() || !deviation.is_finite() || deviation.abs() > PLANE_TOLERANCE_M {
            return false;
        }
        let [min_u, max_u, min_v, max_v] = self.bounds.unwrap_or([u, u, v, v]);
        self.bounds = Some([min_u.min(u), max_u.max(u), min_v.min(v), max_v.max(v)]);
        true
    }

    /// ☀️ Makes an exterior shade from the aperture's top, left or right edge in that order.
    pub fn caster(&self, index: u8, depth: f64, offset: f64) -> Option<[[f64; 3]; 4]> {
        if !depth.is_finite() || depth <= 0.0 || !offset.is_finite() || offset < 0.0 {
            return None;
        }
        let [left, right, bottom, top] = self.bounds?;
        if right - left <= MINIMUM_EDGE_M || top - bottom <= MINIMUM_EDGE_M {
            return None;
        }
        let point = |u, v, w| std::array::from_fn(|axis| self.origin[axis] + self.right[axis] * u + self.up[axis] * v + self.normal[axis] * w);
        let points = match index {
            0 => {
                let edge = top + offset;
                [point(left, edge, 0.0), point(left, edge, depth), point(right, edge, depth), point(right, edge, 0.0)]
            }
            1 | 2 => {
                let edge = if index == 1 { left - offset } else { right + offset };
                [point(edge, bottom, 0.0), point(edge, top, 0.0), point(edge, top, depth), point(edge, bottom, depth)]
            }
            _ => return None,
        };
        points.iter().flatten().all(|coordinate| coordinate.is_finite()).then_some(points)
    }

    /// 🔢️ Exact admitted extrema for comparing retained progress.
    pub fn retained_bounds(&self) -> [u64; 4] {
        self.bounds.map_or([0; 4], |bounds| bounds.map(f64::to_bits))
    }
}
