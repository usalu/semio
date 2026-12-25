//! 📷️ True camera poses of the realistic captures: rings, sideways walks, turns on the spot and a hand-held phone walk. See [`super`].

use super::scene::{add, cross, dot, hash, normalize, scale, sub, V};
use super::{number, vector, TAU};
use super::super::synthetic_scene::look_at_pose;

/// 🎥️ A true camera: its centre and the world axes of image right, image down and view direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Camera {
    pub(super) centre: V,
    pub(super) rows: [V; 3],
}

impl Camera {
    pub(super) fn to_camera(&self, p: V) -> V {
        let q = sub(p, self.centre);
        std::array::from_fn(|k| dot(self.rows[k], q))
    }

    pub(super) fn to_world_direction(&self, d: V) -> V {
        std::array::from_fn(|k| self.rows[0][k] * d[0] + self.rows[1][k] * d[1] + self.rows[2][k] * d[2])
    }
}

/// 🔭️ The camera at `centre` looking at `target`, rolled by `roll` radians, with world `y` up.
pub(super) fn look(centre: V, target: V, roll: f64) -> Camera {
    let forward = normalize(sub(target, centre));
    let level = normalize(cross(forward, [0.0, 1.0, 0.0]));
    let fall = cross(forward, level);
    let (s, c) = roll.sin_cos();
    let right = add(scale(level, c), scale(fall, s));
    let down = add(scale(fall, c), scale(level, -s));
    Camera { centre, rows: [right, down, forward] }
}

/// 〰️ A smooth seeded wobble in `-1..1`.
fn wobble(seed: u64, channel: i64, t: f64) -> f64 {
    let (base, f) = (t.floor(), t - t.floor());
    let at = |k: f64| hash(seed, channel, k as i64, 0) * 2.0 - 1.0;
    let s = f * f * (3.0 - 2.0 * f);
    at(base) * (1.0 - s) + at(base + 1.0) * s
}

fn around(target: V, azimuth: f64, radius: f64, height: f64) -> V {
    [target[0] + radius * azimuth.sin(), height, target[2] + radius * azimuth.cos()]
}

/// 📱️ Frames of the phone walk that approach, stand still and pan fast, in this order; the rest orbit.
pub(super) const PHONE_APPROACH: f64 = 15.0;
pub(super) const PHONE_STILL: f64 = 40.0;
pub(super) const PHONE_PAN: f64 = 48.0;

/// 📱️ The hand-held phone at time `k` counted in sampled frames.
pub(super) fn phone(path: &serde_json::Value, seed: u64, k: f64) -> Camera {
    let target = vector(path, "target", [0.0, 0.55, 0.0]);
    let (radius, height) = (number(path, "radius", 2.3), number(path, "height", 0.95));
    let held = if (PHONE_APPROACH..PHONE_STILL).contains(&k) { 0.0008 } else { 0.02 };
    let shake: V = std::array::from_fn(|c| held * wobble(seed, c as i64, k * 0.9));
    let aim: V = std::array::from_fn(|c| held * wobble(seed, 3 + c as i64, k * 0.9));
    let start = -20.0f64.to_radians();
    let (azimuth, reach, up, swing) = if k < PHONE_APPROACH {
        let t = k / PHONE_APPROACH;
        (start * (1.0 - t), radius + 0.9 * (1.0 - t), height + 0.25 * (1.0 - t), 0.0)
    } else if k < PHONE_STILL {
        (0.0, radius, height, 0.0)
    } else if k < PHONE_PAN {
        (0.0, radius, height, 1.3 * (std::f64::consts::PI * (k - PHONE_STILL) / (PHONE_PAN - PHONE_STILL)).sin().powi(2))
    } else {
        let t = (k - PHONE_PAN) / (number(path, "frames", 90.0) - 1.0 - PHONE_PAN);
        (t * number(path, "sweep", 260.0).to_radians(), radius, height + 0.25 * (t * TAU).sin(), 0.0)
    };
    let centre = add(around(target, azimuth, reach, up), shake);
    let aimed = add(add(target, aim), [swing, 0.0, 0.0]);
    look(centre, aimed, 0.0)
}

fn marker_cube(path: &serde_json::Value, count: usize) -> Vec<Camera> {
    let (radius, mirror) = (number(path, "radius", 3.2), [1.0, -1.0, 1.0]);
    (0..count)
        .map(|i| {
            let angle = TAU * i as f64 / count as f64;
            let eye = [radius * angle.cos(), radius * 0.25, radius * angle.sin()];
            let pose = look_at_pose(eye, [0.0; 3]);
            let columns = [pose.0.r.act([1.0, 0.0, 0.0]), pose.0.r.act([0.0, 1.0, 0.0]), pose.0.r.act([0.0, 0.0, 1.0])];
            let rows: [V; 3] = std::array::from_fn(|row| std::array::from_fn(|column| columns[column][row] * mirror[column]));
            Camera { centre: std::array::from_fn(|k| eye[k] * mirror[k]), rows }
        })
        .collect()
}

/// 🚶️ The `count` cameras of a fixture path, in capture order.
pub(super) fn path(path: &serde_json::Value, seed: u64, count: usize) -> Vec<Camera> {
    let target = vector(path, "target", [0.0, 0.55, 0.0]);
    let roll = number(path, "roll", 0.0).to_radians();
    let radius = number(path, "radius", 2.3);
    let height = number(path, "height", 1.0);
    let at = |i: usize, channel: i64| hash(seed, i as i64, channel, 7) * 2.0 - 1.0;
    let jittered = |i: usize, centre: V| {
        let jitter = number(path, "jitter", 0.02);
        let centre = add(centre, std::array::from_fn(|c| jitter * at(i, c as i64)));
        let aim = add(target, std::array::from_fn(|c| jitter * 2.0 * at(i, 3 + c as i64)));
        look(centre, aim, roll * at(i, 6))
    };
    let kind = path["kind"].as_str().expect("path kind");
    match kind {
        "markerCube" => marker_cube(path, count),
        "phoneWalk" => (0..count).map(|i| phone(path, seed, i as f64)).collect(),
        "ring" => (0..count)
            .map(|i| {
                let t = i as f64 / count as f64;
                let azimuth = number(path, "sweep", 360.0).to_radians() * t;
                let reach = radius + number(path, "radiusSwing", 0.0) * (TAU * 2.0 * t).sin();
                let up = height + number(path, "heightSwing", 0.0) * (TAU * 3.0 * t + 0.7).sin();
                jittered(i, around(target, azimuth, reach, up))
            })
            .collect(),
        "turn" => {
            let position = vector(path, "position", [0.0, 0.95, 2.2]);
            let ahead = sub(target, position);
            (0..count)
                .map(|i| {
                    let angle = number(path, "sweep", 80.0).to_radians() * (i as f64 / (count.max(2) - 1) as f64 - 0.5);
                    let (s, c) = angle.sin_cos();
                    look(position, add(position, [c * ahead[0] + s * ahead[2], ahead[1], -s * ahead[0] + c * ahead[2]]), 0.0)
                })
                .collect()
        }
        "sideways" => (0..count)
            .map(|i| {
                let t = i as f64 / (count.max(2) - 1) as f64;
                let x = number(path, "from", -2.0) * (1.0 - t) + number(path, "to", 2.0) * t;
                let centre = [x + 0.03 * at(i, 0), height + number(path, "heightSwing", 0.15) * (TAU * 2.0 * t).sin(), number(path, "distance", 2.4) + 0.08 * at(i, 1)];
                look(centre, [number(path, "follow", 0.8) * x + 0.05 * at(i, 2), target[1] + 0.05 * at(i, 3), 0.0], roll * at(i, 4))
            })
            .collect(),
        "twoPasses" => {
            let low = count / 2;
            let mut cameras: Vec<Camera> = (0..count)
                .map(|i| {
                    let (index, of, up, shift) = if i < low { (i, low, number(path, "low", 0.45), 0.0) } else { (i - low, count - low, number(path, "high", 1.75), 0.37) };
                    jittered(i, around(target, TAU * (index as f64 / of as f64 + shift), radius, up))
                })
                .collect();
            for i in (1..cameras.len()).rev() {
                cameras.swap(i, (hash(seed, i as i64, 0, 11) * (i + 1) as f64) as usize);
            }
            cameras
        }
        other => panic!("unknown path {other}"),
    }
}
