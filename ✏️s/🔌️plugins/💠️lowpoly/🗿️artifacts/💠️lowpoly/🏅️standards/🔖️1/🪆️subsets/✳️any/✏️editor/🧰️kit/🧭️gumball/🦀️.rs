//! 🧭️ What the gumball and the marquee of the model window are set to: the axis orientation, the pivot and whether a marquee
//! selects through the surface, plus the quaternions of the orientations in view space.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_model::{axes::{euler_degrees_to_quaternion, quaternion_rotation_rows, view_rotation}, snapshot::LowpolyTransform};
use semio_s_artifact_lowpoly_lowpoly_view::utility_params_value;

pub const ORIENTATION_PARAM: &str = "gumballOrientation";
pub const PIVOT_PARAM: &str = "pivot";
pub const SELECT_THROUGH_PARAM: &str = "selectThrough";

/// 🧭️ The orientation words, in the order the window offers them.
pub const ORIENTATIONS: [&str; 3] = ["global", "local", "normal"];

/// 📍️ The pivot words, in the order the window offers them.
pub const PIVOTS: [&str; 5] = ["median", "bounds", "origin", "last", "world"];

const IDENTITY: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

fn product([ax, ay, az, aw]: [f64; 4], [bx, by, bz, bw]: [f64; 4]) -> [f64; 4] {
    [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
}

/// 📦️ The view orientation of an object's own axes, from its document rotation quaternion: the document turn seen through the
/// view's axis convention, so an unturned object has the global axes.
pub fn local_frame(rotation: [f64; 4]) -> [f64; 4] {
    let [x, y, z, w] = view_rotation(IDENTITY);
    product(view_rotation(rotation), [-x, -y, -z, w])
}

/// 📐️ The shortest turn that lays the gumball's Z axis on `normal` (view space); the global axes for a zero normal.
pub fn normal_frame([x, y, z]: [f64; 3]) -> [f64; 4] {
    let length = (x * x + y * y + z * z).sqrt();
    if length < 1e-9 {
        return IDENTITY;
    }
    let [x, y, z] = [x / length, y / length, z / length];
    if z < -0.999_999 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let w = 1.0 + z;
    let norm = (y * y + x * x + w * w).sqrt();
    [-y / norm, x / norm, 0.0, w / norm]
}

/// 🎯️ Where rotation and scaling turn about: the utility param `pivot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LowpolyPivot {
    #[default]
    Median,
    Bounds,
    Origin,
    /// 🖱️ The object or component selected last.
    Last,
    /// 🌍️ The world origin.
    World,
}

impl LowpolyPivot {
    pub fn read(config: &LowpolyConfig) -> Self {
        match utility_params_value(config).get("pivot").and_then(|value| value.as_str()) {
            Some("bounds") => Self::Bounds,
            Some("origin") => Self::Origin,
            Some("last") => Self::Last,
            Some("world") => Self::World,
            _ => Self::Median,
        }
    }

    /// 📍️ The pivot of `points`; `origin` is the point the `Origin` choice means, `last` the point of what was selected last
    /// and `world` the world origin, all in the space of `points`.
    pub fn of(self, points: &[[f64; 3]], origin: [f64; 3], last: Option<[f64; 3]>, world: [f64; 3]) -> [f64; 3] {
        self.of_iter(points.iter().copied(), origin, last, world)
    }

    /// 🔢️ Evaluates a point stream once while fixed pivots skip position traversal.
    pub fn of_iter(self, points: impl Iterator<Item = [f64; 3]>, origin: [f64; 3], last: Option<[f64; 3]>, world: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Origin => origin,
            Self::World => world,
            Self::Last if last.is_some() => last.unwrap_or(origin),
            Self::Bounds => bounds_center(points).unwrap_or(origin),
            Self::Median | Self::Last => {
                let (sum, count) = points.fold(([-0.0_f64; 3], 0_u64), |([x, y, z], count), [a, b, c]| ([x + a, y + b, z + c], count + 1));
                if count == 0 { origin } else { sum.map(|value| value / count as f64) }
            }
        }
    }
    /// 📍️ Expresses the displayed component pivot in coordinates of the edited mesh.
    pub fn component_pivot_in_mesh(self, object: &LowpolyTransform, points: &[[f64; 3]], last: Option<[f64; 3]>) -> [f64; 3] {
        self.component_pivot_in_mesh_iter(object, points.iter().copied(), last)
    }

    /// 📐️ Evaluates the mesh-space pivot directly from selected vertex positions.
    pub fn component_pivot_in_mesh_iter(self, object: &LowpolyTransform, points: impl Iterator<Item = [f64; 3]>, last: Option<[f64; 3]>) -> [f64; 3] {
        if !matches!(self, Self::Bounds) {
            return self.of_iter(points, [0.0; 3], last, world_origin_in(object));
        }
        let rotation = quaternion_rotation_rows(euler_degrees_to_quaternion(object.rotation));
        let scale = object.scale.map(f64::from);
        let document_points = points.map(|point| {
            rotation.map(|row| (0..3).map(|axis| row[axis] * point[axis] * scale[axis]).sum())
        });
        let Some(center) = bounds_center(document_points) else { return [0.0; 3] };
        std::array::from_fn(|axis| {
            if scale[axis] == 0.0 {
                return 0.0;
            }
            rotation.iter().zip(center).map(|(row, part)| row[axis] * part).sum::<f64>() / scale[axis]
        })
    }
}

/// 📐️ Finds one axis-aligned center while reading the points once.
fn bounds_center(mut points: impl Iterator<Item = [f64; 3]>) -> Option<[f64; 3]> {
    let first = points.next()?;
    let (low, high) = points.fold((first, first), |(low, high), point| {
        (std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis])))
    });
    Some(std::array::from_fn(|axis| (low[axis] + high[axis]) * 0.5))
}

/// 🌍️ Where the world origin lies in an object's own space.
pub fn world_origin_in(transform: &LowpolyTransform) -> [f64; 3] {
    let turn = euler_degrees_to_quaternion(transform.rotation);
    let back = transform.position.map(|value| -f64::from(value));
    let inverse = [-turn[0], -turn[1], -turn[2], turn[3]];
    let turned = product(inverse, product([back[0], back[1], back[2], 0.0], turn));
    std::array::from_fn(|axis| {
        let scale = f64::from(transform.scale[axis]);
        if scale == 0.0 { 0.0 } else { turned[axis] / scale }
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
