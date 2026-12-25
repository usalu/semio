//! 🧱️ Geometry, materials and ray casting of the realistic captures. Every surface is a signed distance, so a ray, a
//! measured mesh point and a ground-truth sample all ask the same shapes. See [`super`].
//! <https://iquilezles.org/articles/distfunctions/>

use super::super::synthetic_scene::{cube_face_color, generate_face_markers, FaceMarker};

pub(super) type V = [f64; 3];

/// 📏️ Ray march distance below which a surface counts as hit.
const HIT_EPSILON: f64 = 2e-5;
/// 🚶️ Most sphere tracing steps of one ray through one body.
const MARCH_STEPS: usize = 320;
/// 📐️ Offset of the central differences that give a surface normal.
const NORMAL_STEP: f64 = 1e-4;

pub(super) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn scale(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(super) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(super) fn length(a: V) -> f64 {
    dot(a, a).sqrt()
}

pub(super) fn normalize(a: V) -> V {
    let n = length(a);
    if n < 1e-15 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / n)
    }
}

/// 🎲️ A value in `0..1` fixed by a seed and three integers.
pub(super) fn hash(seed: u64, x: i64, y: i64, z: i64) -> f64 {
    let mut h = seed ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// 🌫️ Solid value noise in `-1..1` on the unit lattice.
pub(super) fn noise(seed: u64, p: V) -> f64 {
    let base = [p[0].floor(), p[1].floor(), p[2].floor()];
    let t: V = std::array::from_fn(|k| {
        let f = p[k] - base[k];
        f * f * (3.0 - 2.0 * f)
    });
    let [x, y, z] = [base[0] as i64, base[1] as i64, base[2] as i64];
    let mut sum = 0.0;
    for corner in 0..8 {
        let d: [i64; 3] = [corner & 1, (corner >> 1) & 1, (corner >> 2) & 1];
        let weight: f64 = (0..3).map(|k| if d[k] == 1 { t[k] } else { 1.0 - t[k] }).product();
        sum += weight * hash(seed, x + d[0], y + d[1], z + d[2]);
    }
    sum * 2.0 - 1.0
}

/// 🌊️ Octaves of [`noise`] from `wavelength` downwards, each half as long and two thirds as strong.
pub(super) fn fbm(seed: u64, p: V, wavelength: f64, octaves: u32) -> f64 {
    let (mut sum, mut total, mut amplitude, mut frequency) = (0.0, 0.0, 1.0, 1.0 / wavelength);
    for octave in 0..octaves {
        sum += amplitude * noise(seed.wrapping_add(u64::from(octave) * 977), scale(p, frequency));
        total += amplitude;
        amplitude *= 0.67;
        frequency *= 2.03;
    }
    sum / total
}

/// 🔷️ One signed distance primitive.
#[derive(Clone)]
pub(super) enum Shape {
    Sphere { centre: V, radius: f64 },
    Block { centre: V, half: V, round: f64, yaw: f64 },
    Cylinder { centre: V, radius: f64, half_height: f64, round: f64 },
    Torus { centre: V, major: f64, minor: f64, upright: bool },
    Capsule { from: V, to: V, radius: f64 },
    Relief { centre: V, half: V, amplitude: f64, wavelength: f64, seed: u64 },
}

fn block_distance(q: V, half: V, round: f64) -> f64 {
    let d: V = std::array::from_fn(|k| q[k].abs() - half[k] + round);
    let outside = length([d[0].max(0.0), d[1].max(0.0), d[2].max(0.0)]);
    outside + d[0].max(d[1]).max(d[2]).min(0.0) - round
}

impl Shape {
    pub(super) fn distance(&self, p: V) -> f64 {
        match *self {
            Self::Sphere { centre, radius } => length(sub(p, centre)) - radius,
            Self::Block { centre, half, round, yaw } => {
                let q = sub(p, centre);
                let (s, c) = yaw.sin_cos();
                block_distance([c * q[0] - s * q[2], q[1], s * q[0] + c * q[2]], half, round)
            }
            Self::Cylinder { centre, radius, half_height, round } => {
                let q = sub(p, centre);
                let d = [q[0].hypot(q[2]) - radius + round, q[1].abs() - half_height + round];
                d[0].max(d[1]).min(0.0) + d[0].max(0.0).hypot(d[1].max(0.0)) - round
            }
            Self::Torus { centre, major, minor, upright } => {
                let q = sub(p, centre);
                let (across, along) = if upright { (q[0].hypot(q[1]), q[2]) } else { (q[0].hypot(q[2]), q[1]) };
                (across - major).hypot(along) - minor
            }
            Self::Capsule { from, to, radius } => {
                let (pa, ba) = (sub(p, from), sub(to, from));
                let h = (dot(pa, ba) / dot(ba, ba)).clamp(0.0, 1.0);
                length(sub(pa, scale(ba, h))) - radius
            }
            Self::Relief { centre, half, amplitude, wavelength, seed } => {
                let q = sub(p, centre);
                let slab = block_distance(q, [half[0], half[1], half[2] + amplitude], 0.0);
                if slab > amplitude {
                    return slab;
                }
                let height = amplitude * fbm(seed, [q[0], q[1], 0.0], wavelength, 3);
                slab.max((q[2] - half[2] - height) * 0.6)
            }
        }
    }

    fn bounds(&self) -> (V, V) {
        let around = |centre: V, half: V| (sub(centre, half), add(centre, half));
        match *self {
            Self::Sphere { centre, radius } => around(centre, [radius; 3]),
            Self::Block { centre, half, yaw, .. } => {
                let (s, c) = yaw.sin_cos();
                around(centre, [c.abs() * half[0] + s.abs() * half[2], half[1], s.abs() * half[0] + c.abs() * half[2]])
            }
            Self::Cylinder { centre, radius, half_height, .. } => around(centre, [radius, half_height, radius]),
            Self::Torus { centre, major, minor, upright } => {
                let r = major + minor;
                around(centre, if upright { [r, r, minor] } else { [r, minor, r] })
            }
            Self::Capsule { from, to, radius } => {
                let low: V = std::array::from_fn(|k| from[k].min(to[k]) - radius);
                let high: V = std::array::from_fn(|k| from[k].max(to[k]) + radius);
                (low, high)
            }
            Self::Relief { centre, half, amplitude, .. } => around(centre, [half[0], half[1], half[2] + amplitude]),
        }
    }
}

/// 🎨️ Solid textures; every colour is a function of the point, so it is the ground truth albedo.
pub(super) enum Material {
    Stone { tint: V },
    Ceramic,
    Mug,
    Cloth,
    Wood,
    Brick,
    Facade,
    Speckle { tint: V },
    Room,
    Plain { tint: V },
    Cube { markers: Box<[Vec<FaceMarker>; 6]>, half: f64 },
}

fn shade(tint: V, factor: f64) -> V {
    tint.map(|channel| (channel * factor).clamp(8.0, 250.0))
}

/// 🧱️ Running bond of identical bricks with identical windows, in wall coordinates.
fn brick(u: f64, v: f64) -> V {
    let (window_u, window_v) = (u.rem_euclid(0.62), v.rem_euclid(0.5));
    if (0.18..0.44).contains(&window_u) && (0.14..0.42).contains(&window_v) {
        let frame = !(0.205..0.415).contains(&window_u) || !(0.165..0.395).contains(&window_v) || (window_u - 0.31).abs() < 0.008;
        return if frame { [228.0, 224.0, 214.0] } else { shade([48.0, 62.0, 84.0], 1.0 + 0.5 * (window_v - 0.28)) };
    }
    let row = (v / 0.075).floor();
    let shifted = u + if (row as i64).rem_euclid(2) == 0 { 0.0 } else { 0.11 };
    let (brick_u, brick_v) = (shifted.rem_euclid(0.22), v - row * 0.075);
    if brick_u < 0.012 || brick_v < 0.012 {
        return shade([186.0, 180.0, 168.0], 1.0 + 0.12 * fbm(71, [brick_u, brick_v, 0.0], 0.012, 2));
    }
    shade([164.0, 82.0, 58.0], 1.0 + 0.45 * fbm(72, [brick_u, brick_v, 0.0], 0.04, 3))
}

impl Material {
    /// 🎨️ Colour in `0..255` at point `p` of a surface facing `normal`.
    pub(super) fn albedo(&self, seed: u64, p: V, normal: V) -> V {
        match self {
            Self::Stone { tint } => {
                let grain = 0.55 * fbm(seed, p, 0.16, 5) + 0.3 * fbm(seed + 31, p, 0.035, 3);
                let speck = noise(seed + 57, scale(p, 1.0 / 0.011));
                let vein = (1.0 - (fbm(seed + 91, p, 0.22, 3) * 9.0).abs()).max(0.0);
                shade(*tint, 1.0 + 0.9 * grain + if speck > 0.45 { 0.35 } else if speck < -0.5 { -0.35 } else { 0.0 } - 0.3 * vein)
            }
            Self::Ceramic => shade([226.0, 224.0, 218.0], 1.0 + 0.018 * fbm(seed, p, 0.03, 3)),
            Self::Mug => {
                let (angle, height) = (p[0].atan2(p[2]), p[1]);
                if angle.abs() < 0.55 && (0.17..0.36).contains(&height) && normal[1].abs() < 0.5 {
                    let (column, line) = ((angle * 0.28 / 0.014).floor() as i64, ((height - 0.17) / 0.014).floor() as i64);
                    if (angle.abs() > 0.52) || !(0.178..0.352).contains(&height) {
                        return [40.0, 62.0, 110.0];
                    }
                    let ink = line % 3 != 2 && hash(seed + 5, column, line, 0) > 0.52;
                    return if ink { [44.0, 40.0, 46.0] } else { [232.0, 214.0, 160.0] };
                }
                Self::Ceramic.albedo(seed, p, normal)
            }
            Self::Cloth => {
                let (i, k) = ((p[0] / 0.11).floor() as i64, (p[2] / 0.11).floor() as i64);
                let base = if (i + k).rem_euclid(2) == 0 { [176.0, 54.0, 52.0] } else { [214.0, 206.0, 184.0] };
                let dot_colour = (p[0].rem_euclid(0.11) - 0.055).hypot(p[2].rem_euclid(0.11) - 0.055) < 0.008 + 0.014 * hash(seed, i, k, 1);
                let tint = if dot_colour { [46.0, 74.0, 96.0] } else { base };
                shade(tint, 1.0 + 0.2 * noise(seed, scale(p, 1.0 / 0.007)) + 0.12 * fbm(seed + 3, p, 0.09, 3))
            }
            Self::Wood => {
                let warp = fbm(seed, [p[0] * 0.3, p[1], p[2]], 0.12, 3);
                let ring = ((p[2] + 0.09 * warp) * 62.0).sin();
                let plank = hash(seed, (p[2] / 0.28).floor() as i64, 0, 0);
                let grain = fbm(seed + 7, [p[0] * 0.12, p[1], p[2]], 0.008, 2);
                shade([150.0, 104.0, 64.0], 0.85 + 0.3 * plank + 0.16 * ring + 0.3 * grain + 0.15 * fbm(seed + 9, p, 0.05, 3))
            }
            Self::Brick => {
                if normal[1] > 0.7 {
                    return shade([92.0, 88.0, 90.0], 1.0 + 0.4 * fbm(seed, p, 0.07, 4));
                }
                let u = if normal[0].abs() > normal[2].abs() { p[2] } else { p[0] };
                brick(u, p[1])
            }
            Self::Facade => {
                let (column, row) = ((p[0] / 0.34).floor() as i64, (p[1] / 0.19).floor() as i64);
                let (in_column, in_row) = (p[0].rem_euclid(0.34), p[1].rem_euclid(0.19));
                if in_column < 0.01 || in_row < 0.01 {
                    return [120.0, 114.0, 104.0];
                }
                let stone = [178.0, 164.0, 140.0];
                let tone = 0.75 + 0.5 * hash(seed, column, row, 2);
                shade(stone, tone + 0.45 * fbm(seed + 11, p, 0.07, 4) + 0.2 * noise(seed + 13, scale(p, 1.0 / 0.012)))
            }
            Self::Speckle { tint } => shade(*tint, 1.0 + 0.6 * fbm(seed, p, 0.09, 4) + 0.25 * noise(seed + 2, scale(p, 1.0 / 0.012))),
            Self::Room => {
                let (u, v) = if normal[1].abs() > 0.5 { (p[0], p[2]) } else if normal[0].abs() > 0.5 { (p[2], p[1]) } else { (p[0], p[1]) };
                let face = (normal[0] * 1.0 + normal[1] * 3.0 + normal[2] * 5.0).round() as i64;
                if normal[1] > 0.5 {
                    return shade([120.0, 112.0, 100.0], 1.0 + 0.5 * fbm(seed + 1, p, 0.4, 5));
                }
                let (i, k) = ((u / 0.73).floor() as i64, (v / 0.61).floor() as i64);
                let poster = hash(seed, i, k, face) > 0.45 && u.rem_euclid(0.73) < 0.5 && v.rem_euclid(0.61) < 0.44;
                if poster {
                    let (a, b) = ((u / 0.09).floor() as i64, (v / 0.07).floor() as i64);
                    let tint: V = std::array::from_fn(|c| 40.0 + 180.0 * hash(seed + c as u64, a, b, face));
                    return shade(tint, 1.0 + 0.3 * fbm(seed + 4, p, 0.05, 3));
                }
                shade([168.0, 166.0, 158.0], 1.0 + 0.22 * fbm(seed + 6, p, 0.25, 5))
            }
            Self::Plain { tint } => shade(*tint, 1.0 + 0.008 * noise(seed, scale(p, 1.0 / 0.05))),
            Self::Cube { markers, half } => {
                let mirrored = [p[0], -p[1], p[2]];
                let axis = if normal[0].abs() > 0.5 { 0 } else if normal[1].abs() > 0.5 { 1 } else { 2 };
                cube_face_color(mirrored, axis, markers, *half).map(f64::from)
            }
        }
    }
}

/// 🌱️ The marker cube of the engine tests as a material, mirrored as their camera sees it.
pub(super) fn cube_material(half: f64) -> Material {
    Material::Cube { markers: Box::new(generate_face_markers(0x5EED_CAFE, 14, half)), half }
}

/// 🗿️ A smooth union of shapes with one material. A `target` body is what the reconstruction is measured on.
pub(super) struct Body {
    pub(super) shapes: Vec<Shape>,
    pub(super) blend: f64,
    pub(super) material: Material,
    pub(super) target: bool,
    pub(super) low: V,
    pub(super) high: V,
    /// 📦️ The box of every shape, so a far shape is not evaluated.
    boxes: Vec<(V, V)>,
}

impl Body {
    pub(super) fn new(shapes: Vec<Shape>, blend: f64, material: Material, target: bool) -> Self {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let boxes: Vec<(V, V)> = shapes.iter().map(Shape::bounds).collect();
        for (a, b) in &boxes {
            low = std::array::from_fn(|k| low[k].min(a[k]));
            high = std::array::from_fn(|k| high[k].max(b[k]));
        }
        Self { shapes, blend, material, target, low, high, boxes }
    }

    pub(super) fn distance(&self, p: V) -> f64 {
        self.shapes.iter().zip(&self.boxes).fold(f64::INFINITY, |a, (shape, (low, high))| {
            let outside: V = std::array::from_fn(|k| (low[k] - p[k]).max(p[k] - high[k]).max(0.0));
            if a.is_finite() && length(outside) >= a.max(0.0) + self.blend && outside != [0.0; 3] {
                return a;
            }
            let b = shape.distance(p);
            if self.blend <= 0.0 || !a.is_finite() {
                return a.min(b);
            }
            let h = (self.blend - (a - b).abs()).max(0.0) / self.blend;
            a.min(b) - h * h * self.blend * 0.25
        })
    }

    pub(super) fn normal(&self, p: V) -> V {
        let at = |k: [f64; 3]| scale(k, self.distance(add(p, scale(k, NORMAL_STEP))));
        normalize(add(add(at([1.0, -1.0, -1.0]), at([-1.0, -1.0, 1.0])), add(at([-1.0, 1.0, -1.0]), at([1.0, 1.0, 1.0]))))
    }

    /// 🚶️ Sphere tracing within the bounding box, up to `limit`.
    fn march(&self, origin: V, direction: V, limit: f64) -> Option<f64> {
        let (mut near, mut far) = (1e-3f64, limit);
        for k in 0..3 {
            let (low, high) = (self.low[k] - 1e-3, self.high[k] + 1e-3);
            if direction[k].abs() < 1e-12 {
                if origin[k] < low || origin[k] > high {
                    return None;
                }
            } else {
                let (a, b) = ((low - origin[k]) / direction[k], (high - origin[k]) / direction[k]);
                near = near.max(a.min(b));
                far = far.min(a.max(b));
            }
        }
        let mut t = near;
        for _ in 0..MARCH_STEPS {
            if t > far {
                return None;
            }
            let d = self.distance(add(origin, scale(direction, t)));
            if d < HIT_EPSILON {
                return Some(t);
            }
            t += d;
        }
        None
    }
}

/// 💡️ One directional light with ambient fill.
#[derive(Clone, Copy)]
pub(super) struct Light {
    pub(super) direction: V,
    pub(super) ambient: f64,
    pub(super) diffuse: f64,
    pub(super) shadows: bool,
}

/// 🌆️ Bodies inside an optional room, seen under one light.
pub(super) struct Scene {
    pub(super) bodies: Vec<Body>,
    pub(super) room: Option<(V, V)>,
    pub(super) room_material: Material,
    pub(super) light: Light,
    pub(super) backdrop: V,
    pub(super) seed: u64,
}

/// 🎯️ The nearest surface of one ray.
pub(super) struct Hit {
    pub(super) t: f64,
    pub(super) point: V,
    pub(super) normal: V,
    pub(super) body: Option<usize>,
}

impl Scene {
    pub(super) fn trace(&self, origin: V, direction: V) -> Option<Hit> {
        let (mut t, mut body, mut wall) = (f64::INFINITY, None, [0.0; 3]);
        if let Some((low, high)) = self.room {
            for k in 0..3 {
                if direction[k].abs() > 1e-12 {
                    let side = if direction[k] > 0.0 { high[k] } else { low[k] };
                    let exit = (side - origin[k]) / direction[k];
                    if exit > 0.0 && exit < t {
                        t = exit;
                        wall = [0.0; 3];
                        wall[k] = -direction[k].signum();
                    }
                }
            }
        }
        for (index, candidate) in self.bodies.iter().enumerate() {
            if let Some(found) = candidate.march(origin, direction, t) {
                if found < t {
                    (t, body) = (found, Some(index));
                }
            }
        }
        if !t.is_finite() {
            return None;
        }
        let point = add(origin, scale(direction, t));
        let normal = body.map_or(wall, |index| self.bodies[index].normal(point));
        Some(Hit { t, point, normal, body })
    }

    pub(super) fn albedo(&self, hit: &Hit) -> V {
        let material = hit.body.map_or(&self.room_material, |index| &self.bodies[index].material);
        material.albedo(self.seed.wrapping_add(hit.body.map_or(0, |index| index as u64 * 101 + 13)), hit.point, hit.normal)
    }

    /// 🌤️ The colour a ray sees: albedo under the light, with cast shadows when the light asks for them.
    pub(super) fn radiance(&self, origin: V, direction: V) -> V {
        let Some(hit) = self.trace(origin, direction) else { return self.backdrop };
        let light = normalize(self.light.direction);
        let mut facing = dot(hit.normal, light).max(0.0);
        if self.light.shadows && facing > 0.0 {
            let from = add(hit.point, scale(hit.normal, 2e-3));
            if self.bodies.iter().any(|body| body.march(from, light, 20.0).is_some()) {
                facing = 0.0;
            }
        }
        scale(self.albedo(&hit), self.light.ambient + self.light.diffuse * facing)
    }

    /// 📏️ Unsigned distance of `p` from the nearest true surface and the body it belongs to.
    pub(super) fn surface(&self, p: V) -> (f64, Option<usize>) {
        let mut best = (self.room.map_or(f64::INFINITY, |(low, high)| (0..3).map(|k| (p[k] - low[k]).abs().min((high[k] - p[k]).abs())).fold(f64::INFINITY, f64::min)), None);
        for (index, body) in self.bodies.iter().enumerate() {
            let outside: V = std::array::from_fn(|k| (body.low[k] - p[k]).max(p[k] - body.high[k]).max(0.0));
            if length(outside) < best.0 {
                let d = body.distance(p).abs();
                if d < best.0 {
                    best = (d, Some(index));
                }
            }
        }
        best
    }

    /// 🎨️ The true albedo of the surface point nearest to `p`.
    pub(super) fn albedo_near(&self, p: V) -> V {
        let (_, body) = self.surface(p);
        let hit = match body {
            Some(index) => {
                let candidate = &self.bodies[index];
                let mut point = p;
                for _ in 0..4 {
                    point = sub(point, scale(candidate.normal(point), candidate.distance(point)));
                }
                Hit { t: 0.0, point, normal: candidate.normal(point), body }
            }
            None => {
                let Some((low, high)) = self.room else { return self.backdrop };
                let (axis, side) = (0..3).flat_map(|k| [(k, false), (k, true)]).min_by(|&(a, x), &(b, y)| (p[a] - if x { high[a] } else { low[a] }).abs().total_cmp(&(p[b] - if y { high[b] } else { low[b] }).abs())).unwrap_or((1, false));
                let (mut point, mut normal) = (p, [0.0; 3]);
                point[axis] = if side { high[axis] } else { low[axis] };
                normal[axis] = if side { -1.0 } else { 1.0 };
                Hit { t: 0.0, point, normal, body: None }
            }
        };
        self.albedo(&hit)
    }

    /// 📦️ The box around every target body.
    pub(super) fn target_bounds(&self) -> (V, V) {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for body in self.bodies.iter().filter(|body| body.target) {
            low = std::array::from_fn(|k| low[k].min(body.low[k]));
            high = std::array::from_fn(|k| high[k].max(body.high[k]));
        }
        (low, high)
    }
}

fn block(centre: V, half: V, round: f64, yaw: f64) -> Shape {
    Shape::Block { centre, half, round, yaw }
}

/// 🗿️ A figure on a plinth: rounded parts blended like carved stone, about 1.2 tall.
fn statue(tint: V) -> Body {
    let capsule = |from: V, to: V, radius: f64| Shape::Capsule { from, to, radius };
    Body::new(
        vec![
            block([0.0, 0.09, 0.0], [0.32, 0.09, 0.26], 0.025, 0.0),
            capsule([-0.1, 0.2, 0.0], [-0.07, 0.55, 0.0], 0.085),
            capsule([0.13, 0.2, 0.08], [0.07, 0.55, 0.0], 0.08),
            capsule([0.0, 0.55, 0.0], [0.02, 0.82, -0.02], 0.155),
            capsule([-0.2, 0.8, 0.0], [0.2, 0.8, -0.02], 0.085),
            capsule([-0.22, 0.78, 0.0], [-0.33, 0.52, 0.12], 0.055),
            capsule([0.22, 0.78, -0.02], [0.36, 0.98, 0.1], 0.052),
            Shape::Sphere { centre: [0.0, 1.05, 0.01], radius: 0.13 },
            capsule([0.0, 1.05, 0.13], [0.0, 1.02, 0.16], 0.028),
            Shape::Torus { centre: [0.02, 0.68, -0.01], major: 0.15, minor: 0.032, upright: false },
            Shape::Sphere { centre: [0.37, 1.02, 0.11], radius: 0.075 },
        ],
        0.05,
        Material::Stone { tint },
        true,
    )
}

/// ☕️ A closed white mug with a handle and a small printed label, about 0.5 tall.
fn mug() -> Body {
    Body::new(
        vec![
            Shape::Cylinder { centre: [0.0, 0.26, 0.0], radius: 0.28, half_height: 0.26, round: 0.02 },
            Shape::Torus { centre: [-0.34, 0.27, 0.0], major: 0.13, minor: 0.035, upright: true },
            Shape::Torus { centre: [0.0, 0.515, 0.0], major: 0.258, minor: 0.02, upright: false },
        ],
        0.015,
        Material::Mug,
        true,
    )
}

/// 🏢️ A building-like brick block with identical windows and a roof parapet.
fn building() -> Body {
    Body::new(
        vec![
            block([0.0, 0.5, 0.0], [0.93, 0.5, 0.62], 0.004, 0.0),
            block([-0.45, 1.09, 0.0], [0.34, 0.1, 0.45], 0.004, 0.0),
            block([0.55, 1.05, 0.15], [0.14, 0.06, 0.14], 0.004, 0.0),
        ],
        0.0,
        Material::Brick,
        true,
    )
}

/// 🏛️ A facade: a slab with a noisy stone face, pilasters, a cornice, sills and a doorway arch.
fn facade(seed: u64) -> Body {
    let mut shapes = vec![Shape::Relief { centre: [0.0, 0.8, -0.12], half: [2.6, 1.15, 0.1], amplitude: 0.035, wavelength: 0.28, seed }];
    shapes.extend([-2.45, -1.2, 0.15, 1.4, 2.45].map(|x| block([x, 0.75, 0.01], [0.085, 1.05, 0.085], 0.015, 0.0)));
    shapes.extend([1.72, 0.0].map(|y| block([0.0, y, 0.03], [2.6, 0.065, 0.11], 0.012, 0.0)));
    for (index, x) in [-1.83, -0.52, 0.78, 1.94].into_iter().enumerate() {
        let height = 0.72 + 0.08 * (index % 2) as f64;
        shapes.push(block([x, height, 0.02], [0.3, 0.035, 0.1], 0.008, 0.0));
        shapes.push(block([x, height + 0.62, 0.0], [0.34, 0.05, 0.08], 0.01, 0.0));
        shapes.extend([-0.29, 0.29].map(|side| block([x + side, height + 0.31, -0.005], [0.035, 0.29, 0.06], 0.008, 0.0)));
    }
    shapes.push(Shape::Torus { centre: [0.15, 1.45, 0.0], major: 0.3, minor: 0.05, upright: true });
    Body::new(shapes, 0.0, Material::Facade, true)
}

/// 🧸️ Objects around the middle that are not measured: boxes, balls and cans at `radius`.
fn clutter(seed: u64, radius: f64, count: usize) -> Vec<Body> {
    (0..count)
        .map(|index| {
            let i = index as i64;
            let angle = std::f64::consts::TAU * (index as f64 + 0.6 * hash(seed, i, 1, 0)) / count as f64;
            let reach = radius + 0.3 * hash(seed, i, 2, 0);
            let size = 0.07 + 0.11 * hash(seed, i, 3, 0);
            let (x, z) = (reach * angle.cos(), reach * angle.sin());
            let tint: V = std::array::from_fn(|c| 55.0 + 170.0 * hash(seed, i, 4, c as i64));
            let shape = match index % 3 {
                0 => block([x, size * 0.8, z], [size, size * 0.8, size * 0.7], 0.01, angle * 1.7),
                1 => Shape::Sphere { centre: [x, size * 0.8, z], radius: size * 0.8 },
                _ => Shape::Cylinder { centre: [x, size, z], radius: size * 0.55, half_height: size, round: 0.01 },
            };
            Body::new(vec![shape], 0.0, Material::Speckle { tint }, false)
        })
        .collect()
}

/// 🪵️ A table top whose surface is the plane `y = 0`.
fn table(material: Material) -> Body {
    Body::new(vec![block([0.0, -0.05, 0.0], [1.75, 0.05, 1.75], 0.01, 0.0)], 0.0, material, false)
}

/// 🌆️ The scene of a fixture `object` name.
pub(super) fn build(object: &str, seed: u64, light: Light) -> Scene {
    let room = Some(([-4.0, -0.8, -4.0], [4.0, 2.9, 4.0]));
    let mut scene = Scene { bodies: Vec::new(), room, room_material: Material::Room, light, backdrop: [35.0, 35.0, 40.0], seed };
    match object {
        "statue" => {
            scene.bodies.push(statue([148.0, 134.0, 116.0]));
            scene.bodies.push(table(Material::Wood));
            scene.bodies.extend(clutter(seed + 1, 1.15, 9));
        }
        "mug" => {
            scene.bodies.push(mug());
            scene.bodies.push(table(Material::Cloth));
            scene.bodies.extend(clutter(seed + 1, 1.4, 4));
        }
        "building" => {
            scene.bodies.push(building());
            scene.bodies.push(table(Material::Speckle { tint: [116.0, 122.0, 98.0] }));
            scene.bodies.extend(clutter(seed + 1, 1.45, 5));
        }
        "markerCube" => {
            scene.bodies.push(Body::new(vec![block([0.0; 3], [1.0; 3], 0.0, 0.0)], 0.0, cube_material(1.0), true));
            scene.room = None;
        }
        "wallRelief" => scene.bodies.push(facade(seed)),
        "blankWall" => {
            scene.bodies.push(Body::new(vec![block([0.0, 0.9, -0.1], [3.9, 1.7, 0.1], 0.0, 0.0)], 0.0, Material::Plain { tint: [196.0, 194.0, 188.0] }, true));
            scene.room_material = Material::Plain { tint: [196.0, 194.0, 188.0] };
        }
        "mixed" => {
            let pick = seed % 3;
            let tint: V = std::array::from_fn(|c| 60.0 + 150.0 * hash(seed, c as i64, 9, 9));
            scene.bodies.push(match pick {
                0 => statue(tint),
                1 => mug(),
                _ => building(),
            });
            scene.bodies.push(table(match seed % 4 {
                0 => Material::Wood,
                1 => Material::Cloth,
                2 => Material::Speckle { tint },
                _ => Material::Stone { tint },
            }));
            scene.bodies.extend(clutter(seed + 1, 1.2, 5));
        }
        other => panic!("unknown object {other}"),
    }
    scene
}
