//! 🎯 Ray queries against an editable elevation grid.

use super::{projection, TerrainGridTopology, TerrainSessionCore, ELEVATION_GRID_TILE};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};

#[derive(semio_framework_value::FromValue)]
#[value(deny_unknown_fields)]
struct TerrainGridRay {
    origin: [f64; 3],
    direction: [f64; 3],
}

/// ⛰️ World position, WGS84 longitude and latitude, and nearest `[column from west, row from south]`.
#[derive(Debug, PartialEq, semio_framework_value::ToValue)]
pub struct TerrainGridHit {
    pub position: [f64; 3],
    pub coordinates: [f64; 2],
    pub sample: [u32; 2],
}

impl TerrainSessionCore {
    /// 🌄 Returns the nearest forward intersection with the embedded grid's rendered triangles.
    pub fn pick_elevation_grid(&self, origin: [f64; 3], direction: [f64; 3]) -> Option<TerrainGridHit> {
        let grid = self.elevation_grid.as_ref()?;
        if !origin.into_iter().chain(direction).all(f64::is_finite) {
            return None;
        }
        let scale = direction.into_iter().map(f64::abs).fold(0.0, f64::max);
        if scale == 0.0 {
            return None;
        }
        let direction = direction.map(|component| component / scale);
        let [west, south, east, north] = grid.bounds;
        let lower = projection::lonlat_to_local_meters(west, south, self.origin_lon, self.origin_lat);
        let upper = projection::lonlat_to_local_meters(east, north, self.origin_lon, self.origin_lat);
        let mut entrance: f64 = 0.0;
        let mut exit = f64::INFINITY;
        for (axis, (lower, upper)) in [(lower.0, upper.0), (lower.1, upper.1)].into_iter().enumerate() {
            let lower = f64::from(lower as f32);
            let upper = f64::from(upper as f32);
            if direction[axis] == 0.0 {
                if !(lower..=upper).contains(&origin[axis]) {
                    return None;
                }
            } else {
                let start = (lower - origin[axis]) / direction[axis];
                let end = (upper - origin[axis]) / direction[axis];
                entrance = entrance.max(start.min(end));
                exit = exit.min(start.max(end));
                if entrance > exit {
                    return None;
                }
            }
        }
        let (z, x, y) = ELEVATION_GRID_TILE;
        let mesh = self.tile_mesh(z, x, y)?;
        if mesh.indices.is_empty() {
            return None;
        }
        let [width, height] = grid.dimensions()?;
        let topology = TerrainGridTopology::new([width, height], grid.missing_samples.as_deref());
        let (distance, face) = nearest_face(&mesh.positions, topology, [width, height].map(|extent| extent as usize), origin, direction, [entrance, exit])?;
        let position = std::array::from_fn(|axis| direction[axis].mul_add(distance, origin[axis]));
        let (lon, lat) = projection::local_meters_to_lonlat(position[0], position[1], self.origin_lon, self.origin_lat);
        let sample_index = |fraction: f64, extent| {
            let cells = f64::from(extent - 1);
            (fraction * cells).round().clamp(0.0, cells) as u32
        };
        let fractions = [(lon - west) / (east - west), (lat - south) / (north - south)];
        let sample = if grid.missing_samples.is_none() {
            [sample_index(fractions[0], width), sample_index(fractions[1], height)]
        } else {
            let x = fractions[0] * f64::from(width - 1);
            let y = fractions[1] * f64::from(height - 1);
            let distance = |[column, row]: [u32; 2]| {
                (x - f64::from(column)).powi(2) + (y - f64::from(row)).powi(2)
            };
            face.map(|vertex| topology.sample(vertex)).into_iter()
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b)).then_with(|| a.cmp(&b)))?
        };
        Some(TerrainGridHit { position, coordinates: [lon.clamp(west, east), lat.clamp(south, north)], sample })
    }

    /// 🌐 Decodes a browser ray and publishes the same geographic hit as native hosts.
    pub fn pick_elevation_grid_json(&self, ray_json: &str) -> String {
        let hit = from_json_str::<TerrainGridRay>(ray_json, JsonMemberPolicy::Reject)
            .ok().and_then(|ray| self.pick_elevation_grid(ray.origin, ray.direction));
        hit.map_or_else(|| "null".to_owned(), |hit| to_json_string(&hit))
    }
}

/// 🚶 Tests only the cells under the ray, strip by strip along its faster horizontal axis, and stops once no later
/// strip can hold a nearer face. Equal distances resolve in the renderer's face order.
/// @see http://www.cse.yorku.ca/~amana/research/grid.pdf
fn nearest_face(
    positions: &[f32],
    topology: TerrainGridTopology<'_>,
    [width, height]: [usize; 2],
    origin: [f64; 3],
    direction: [f64; 3],
    [entrance, exit]: [f64; 2],
) -> Option<(f64, [u32; 3])> {
    let vertex = |index: u32| std::array::from_fn(|axis| f64::from(positions[index as usize * 3 + axis]));
    let lines: [Vec<f64>; 2] = [
        (0..width).map(|column| f64::from(positions[column * 3])).collect(),
        (0..height).map(|row| -f64::from(positions[row * width * 3 + 1])).collect(),
    ];
    let start = [origin[0], -origin[1]];
    let step = [direction[0], -direction[1]];
    let span = [0, 1].map(|axis| (lines[axis][lines[axis].len() - 1] - lines[axis][0]).abs());
    let margin = [0, 1].map(|axis| {
        let line = &lines[axis];
        span[axis] / (line.len() - 1) as f64 * 1.0e-5 + 1.0e-9 * line[0].abs().max(line[line.len() - 1].abs()).max(1.0)
    });
    let cells = |axis: usize, from: f64, to: f64| {
        let line = &lines[axis];
        let first = line[1..].partition_point(|&edge| edge < from.min(to) - margin[axis]);
        let last = line[..line.len() - 1].partition_point(|&edge| edge <= from.max(to) + margin[axis]);
        first..last.max(first)
    };
    let at = |axis: usize, distance: f64| if step[axis] == 0.0 { start[axis] } else { step[axis].mul_add(distance, start[axis]) };
    let rate = [0, 1].map(|axis| step[axis].abs() * (lines[axis].len() - 1) as f64 / span[axis].max(f64::MIN_POSITIVE));
    let major = usize::from(rate[1] > rate[0]);
    let minor = 1 - major;
    let mut strips = cells(major, at(major, entrance), at(major, exit));
    let mut best: Option<(f64, [u32; 3], [u32; 3])> = None;
    while let Some(strip) = if step[major] < 0.0 { strips.next_back() } else { strips.next() } {
        let [near, far] = if step[major] == 0.0 {
            [0.0, f64::INFINITY]
        } else {
            let first = (lines[major][strip] - margin[major] - start[major]) / step[major];
            let second = (lines[major][strip + 1] + margin[major] - start[major]) / step[major];
            [first.min(second).max(0.0), first.max(second)]
        };
        if far < 0.0 {
            continue;
        }
        if best.is_some_and(|(distance, ..)| distance < near) {
            break;
        }
        for cross in cells(minor, at(minor, near), at(minor, far)) {
            let [column, row] = if major == 0 { [strip, cross] } else { [cross, strip] }.map(|index| index as u32);
            for (half, face) in topology.cell_faces(row, column).into_iter().enumerate() {
                let Some(face) = face else { continue };
                let [a, b, c] = face.vertices.map(vertex);
                let Some(distance) = triangle_hit(origin, direction, a, b, c) else { continue };
                let order = [row, column, half as u32];
                if best.is_none_or(|(nearest, first, _)| distance.total_cmp(&nearest).then(order.cmp(&first)).is_lt()) {
                    best = Some((distance, order, face.vertices));
                }
            }
        }
    }
    best.map(|(distance, _, vertices)| (distance, vertices))
}

fn triangle_hit(origin: [f64; 3], direction: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<f64> {
    let subtract = |left: [f64; 3], right: [f64; 3]| std::array::from_fn(|axis| left[axis] - right[axis]);
    let dot = |left: [f64; 3], right: [f64; 3]| left[0] * right[0] + left[1] * right[1] + left[2] * right[2];
    let cross = |left: [f64; 3], right: [f64; 3]| [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ];
    let ab = subtract(b, a);
    let ac = subtract(c, a);
    let perpendicular = cross(direction, ac);
    let determinant = dot(ab, perpendicular);
    if determinant == 0.0 {
        return None;
    }
    let offset = subtract(origin, a);
    let u = dot(offset, perpendicular) / determinant;
    let transverse = cross(offset, ab);
    let v = dot(direction, transverse) / determinant;
    let tolerance = 4.0 * f64::from(f32::EPSILON);
    if u < -tolerance || v < -tolerance || u + v > 1.0 + tolerance {
        return None;
    }
    let distance = dot(ac, transverse) / determinant;
    (distance.is_finite() && distance >= 0.0).then_some(distance)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
