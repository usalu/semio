//! 📐️ The orbit camera: the model turns about the centre of its bounds and is framed by its bounding sphere, so it keeps
//! its size while it orbits. Camera space is `Rz(roll) · Rx(pitch) · Ry(-yaw) · (p - centre)`, the viewer on `+z`.

/// 🔭️ The vertical opening of the perspective camera in degrees.
pub const FIELD_OF_VIEW: f64 = 30.0;

/// 🔭️ One framed camera.
#[derive(Clone, Copy, Debug)]
pub struct View {
    rows: [[f64; 3]; 3],
    centre: [f64; 3],
    distance: Option<f64>,
    scale: f64,
    middle: [f64; 2],
}

/// 📍️ A projected vertex: local units, and a nearness that is affine on the screen, larger is nearer.
#[derive(Clone, Copy, Debug, Default)]
pub struct Projected {
    pub at: [f64; 2],
    pub near: f64,
}

impl View {
    /// 🔭️ Frames a model of `radius` about `centre` into `fit` units in the middle of `size`.
    pub fn new(angles: [f64; 3], perspective: bool, centre: [f64; 3], radius: f64, size: [f64; 2], fit: f64) -> Self {
        let [(sy, cy), (sp, cp), (sr, cr)] = angles.map(|angle| angle.to_radians().sin_cos());
        let turned = [[cy, 0.0, -sy], [-sp * sy, cp, -sp * cy], [cp * sy, sp, cp * cy]];
        let rows = [
            std::array::from_fn(|axis| cr * turned[0][axis] - sr * turned[1][axis]),
            std::array::from_fn(|axis| sr * turned[0][axis] + cr * turned[1][axis]),
            turned[2],
        ];
        let half = (FIELD_OF_VIEW * 0.5).to_radians();
        let distance = perspective.then(|| radius / half.sin());
        let scale = fit * 0.5 / if perspective { half.tan() } else { radius };
        Self { rows, centre, distance, scale, middle: [size[0] * 0.5, size[1] * 0.5] }
    }

    /// 🎥️ A model point in camera space.
    pub fn camera(&self, point: [f64; 3]) -> [f64; 3] {
        let from: [f64; 3] = std::array::from_fn(|axis| point[axis] - self.centre[axis]);
        self.rows.map(|row| row[0] * from[0] + row[1] * from[1] + row[2] * from[2])
    }

    /// 📍️ A camera point on the card.
    pub fn project(&self, [x, y, z]: [f64; 3]) -> Projected {
        let shrink = self.distance.map_or(1.0, |distance| 1.0 / (distance - z));
        let near = if self.distance.is_some() { shrink } else { z };
        Projected { at: [self.middle[0] + x * self.scale * shrink, self.middle[1] - y * self.scale * shrink], near }
    }

    /// 👁️ The direction from a camera point towards the viewer.
    pub fn towards(&self, point: [f64; 3]) -> [f64; 3] {
        self.distance.map_or([0.0, 0.0, 1.0], |distance| [-point[0], -point[1], distance - point[2]])
    }

    /// 📏️ The nearness difference below which two surfaces are at the same depth.
    pub fn tolerance(&self, radius: f64) -> f64 {
        radius * 1e-6 / self.distance.map_or(1.0, |distance| distance * distance)
    }
}
