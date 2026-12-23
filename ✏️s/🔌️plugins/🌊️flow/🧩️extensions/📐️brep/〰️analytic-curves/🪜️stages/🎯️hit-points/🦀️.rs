//! 🎯️ Typed intersection hit points published as a list of point dictionaries, never joined into topology.

use super::fields::Field;

const CAPACITY: usize = 4;
const FIELDS: usize = 8;
const ORDINALS: [&str; CAPACITY] = ["0", "1", "2", "3"];

/// 🎯️ Up to four hits: the point, then either both curve parameters and the tangency flag, or the curve parameter and the surface `(u, v)`.
pub struct HitPoints {
    count: usize,
    names: [&'static str; 3],
    points: [[f64; 3]; CAPACITY],
    values: [[f64; 3]; CAPACITY],
    tangents: Option<[bool; CAPACITY]>,
}

impl HitPoints {
    pub fn curves(hits: [Option<([f64; 3], f64, f64, bool)>; CAPACITY]) -> Self {
        let mut list = Self { count: 0, names: ["parameterA", "parameterB", "tangent"], points: [[0.0; 3]; CAPACITY], values: [[0.0; 3]; CAPACITY], tangents: Some([false; CAPACITY]) };
        for (point, first, second, tangent) in hits.into_iter().flatten() {
            if let Some(tangents) = &mut list.tangents { tangents[list.count] = tangent; }
            list.push(point, [first, second, 0.0]);
        }
        list
    }

    pub fn surface(hits: [Option<([f64; 3], f64, f64, f64)>; CAPACITY]) -> Self {
        let mut list = Self { count: 0, names: ["parameter", "u", "v"], points: [[0.0; 3]; CAPACITY], values: [[0.0; 3]; CAPACITY], tangents: None };
        for (point, parameter, u, v) in hits.into_iter().flatten() {
            list.push(point, [parameter, u, v]);
        }
        list
    }

    fn push(&mut self, point: [f64; 3], values: [f64; 3]) {
        self.points[self.count] = point;
        self.values[self.count] = values;
        self.count += 1;
    }

    pub fn field(&self, index: usize) -> Option<(&'static str, Field<'static>)> {
        if index >= self.count * FIELDS {
            return match index - self.count * FIELDS {
                0 => Some(("$schema", Field::SectionSchema)),
                1 => Some(("points", Field::SectionPayload)),
                _ => None,
            };
        }
        let row = index / FIELDS;
        Some(match index % FIELDS {
            0 => ("$schema", Field::Text("point")),
            axis @ 1..=3 => (["x", "y", "z"][axis - 1], Field::Decimal(self.points[row][axis - 1])),
            value @ 4..=5 => (self.names[value - 4], Field::Decimal(self.values[row][value - 4])),
            6 => (self.names[2], self.tangents.map_or(Field::Decimal(self.values[row][2]), |tangents| Field::Flag(tangents[row]))),
            _ => (ORDINALS[row], Field::SectionMember),
        })
    }
}
