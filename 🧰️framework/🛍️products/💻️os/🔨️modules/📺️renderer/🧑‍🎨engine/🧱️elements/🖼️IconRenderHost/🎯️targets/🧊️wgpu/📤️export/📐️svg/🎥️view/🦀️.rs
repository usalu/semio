//! 🎥️ Camera matrices of one drawing and the projection of scene points into centred pixels.

use ui_scene::math::Vec3;

use crate::request::{IconRenderCameraPose, IconRenderRequestFields};

pub(super) type ClipMatrix = [[f64; 4]; 4];

/// 🔭️ One camera over one posed subject: points are given in the subject's rotated and scaled frame, translation is applied in double precision.
pub(super) struct DrawingView {
    pub model: ClipMatrix,
    pub view_proj: ClipMatrix,
    pub dimensions: (u32, u32),
    towards: [f64; 3],
    eye: [f64; 3],
    parallel: bool,
}

const EDGE_ON: f64 = 1e-12;

impl DrawingView {
    pub(super) fn new(request: &IconRenderRequestFields, camera: &IconRenderCameraPose, dimensions: (u32, u32), origin: Option<[f64; 3]>) -> Self {
        let mut model = crate::request::icon_render_model(request).cols.map(|column| column.map(f64::from));
        if let Some(origin) = origin { model[3][..3].copy_from_slice(&origin); }
        let offset: [f64; 3] = std::array::from_fn(|axis| camera.position[axis] - camera.target[axis]);
        let length = offset.iter().map(|value| value * value).sum::<f64>().sqrt();
        Self {
            model,
            view_proj: camera_view_projection(camera, dimensions, request.fit.as_ref().is_some_and(|fit| fit.enabled)),
            dimensions,
            towards: if length > f64::EPSILON { offset.map(|value| value / length) } else { [0.0, 0.0, 1.0] },
            eye: std::array::from_fn(|axis| camera.position[axis] - model[3][axis]),
            parallel: camera.parallel,
        }
    }

    /// 👁️ The cosine between a face normal and the direction to the viewer, zero when the face is seen edge-on.
    pub(super) fn facing(&self, point: [f32; 3], normal: [f64; 3]) -> f64 {
        let towards: [f64; 3] = if self.parallel { self.towards } else { std::array::from_fn(|axis| self.eye[axis] - f64::from(point[axis])) };
        let length = towards.iter().map(|value| value * value).sum::<f64>().sqrt();
        let value = (0..3).map(|axis| normal[axis] * towards[axis]).sum::<f64>() / length;
        if value.abs() > EDGE_ON { value } else { 0.0 }
    }

    /// 🗡️ A world plane in the posed subject frame.
    pub(super) fn posed(&self, origin: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|axis| origin[axis] - self.model[3][axis])
    }

    /// 🧢️ Whether the viewer is on the side of a world plane its normal points to, so that a cut face shows.
    pub(super) fn sees(&self, origin: [f64; 3], normal: [f64; 3]) -> bool {
        let Some(normal) = semio_renderer_projected_linework::section::normalize_normal(normal) else { return false };
        let origin = self.posed(origin);
        let towards: [f64; 3] = if self.parallel { self.towards } else { std::array::from_fn(|axis| self.eye[axis] - origin[axis]) };
        let along = (0..3).map(|axis| normal[axis] * towards[axis]).sum::<f64>();
        along > if self.parallel { 1e-6 } else { 0.0 }
    }

    /// 📦️ Homogeneous clip coordinates of a point of the posed subject frame.
    pub(super) fn clip(&self, point: [f64; 3]) -> [f64; 4] {
        transform_clip_coordinates(self.view_proj, [point[0] + self.model[3][0], point[1] + self.model[3][1], point[2] + self.model[3][2], 1.0])
    }

    pub(super) fn clip_single(&self, point: [f32; 3]) -> [f64; 4] {
        self.clip(point.map(f64::from))
    }

    pub(super) fn screen(&self, point: [f64; 4]) -> [f64; 3] {
        project_precise(point, self.dimensions)
    }
}

pub(super) fn camera_view_projection(camera: &IconRenderCameraPose, dimensions: (u32, u32), fit: bool) -> ClipMatrix {
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let norm = |vector: [f64; 3]| vector[0].hypot(vector[1]).hypot(vector[2]);
    let normalized = |vector: [f64; 3]| vector.map(|component| component / norm(vector));
    let eye = camera.position;
    let mut z = std::array::from_fn(|axis| eye[axis] - camera.target[axis]);
    if norm(z) <= f64::EPSILON {
        z = [0.0, 0.0, 1.0];
    }
    z = normalized(z);
    let mut x = cross(camera.up, z);
    if norm(x) <= f64::EPSILON {
        z[if camera.up[2].abs() == 1.0 { 0 } else { 2 }] += 0.0001;
        z = normalized(z);
        x = cross(camera.up, z);
    }
    x = normalized(x);
    let y = cross(z, x);
    let offset = |direction: [f64; 3]| -(0..3).map(|axis| direction[axis] * eye[axis]).sum::<f64>();
    let view = [
        [x[0], y[0], z[0], 0.0],
        [x[1], y[1], z[1], 0.0],
        [x[2], y[2], z[2], 0.0],
        [offset(x), offset(y), offset(z), 1.0],
    ];
    let near = 0.1;
    let offset: [f64; 3] = std::array::from_fn(|axis| camera.position[axis] - camera.target[axis]);
    let distance = offset[0].hypot(offset[1]).hypot(offset[2]);
    let far = if fit { 10_000.0_f64.max(2.0 * distance) } else { 10_000.0 };
    let projection = if camera.parallel {
        let width = f64::from(dimensions.0) / camera.zoom;
        let height = f64::from(dimensions.1) / camera.zoom;
        [[2.0 / width, 0.0, 0.0, 0.0], [0.0, 2.0 / height, 0.0, 0.0], [0.0, 0.0, -2.0 / (far - near), 0.0], [0.0, 0.0, -(far + near) / (far - near), 1.0]]
    } else {
        let f = camera.zoom / (camera.fov.to_radians() * 0.5).tan();
        let aspect = f64::from(dimensions.0) / f64::from(dimensions.1);
        [[f / aspect, 0.0, 0.0, 0.0], [0.0, f, 0.0, 0.0], [0.0, 0.0, -(far + near) / (far - near), -1.0], [0.0, 0.0, -(2.0 * far * near) / (far - near), 0.0]]
    };
    view.map(|column| transform_clip_coordinates(projection, column))
}

pub(super) fn transform_clip_coordinates(matrix: ClipMatrix, xyz: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|row| (0..4).map(|column| matrix[column][row] * xyz[column]).sum())
}

pub(super) fn transform_clip_precise(matrix: ClipMatrix, point: Vec3) -> [f64; 4] {
    transform_clip_coordinates(matrix, [f64::from(point.x), f64::from(point.y), f64::from(point.z), 1.0])
}

pub(super) fn project_precise(point: [f64; 4], dimensions: (u32, u32)) -> [f64; 3] {
    [point[0] / point[3] * f64::from(dimensions.0) * 0.5, -point[1] / point[3] * f64::from(dimensions.1) * 0.5, point[2] / point[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_visibility_is_independent_of_normal_scale() {
        for parallel in [true, false] {
            let view = DrawingView { model: [[0.0; 4]; 4], view_proj: [[0.0; 4]; 4], dimensions: (1, 1), towards: [1.0, 0.0, 0.0], eye: [1.0, 0.0, 0.0], parallel };
            for scale in [1.0, 1.7e308, 1e-320] {
                assert!(view.sees([0.0; 3], [scale, scale, 0.0]));
                assert!(!view.sees([0.0; 3], [-scale, -scale, 0.0]));
            }
            assert!(!view.sees([0.0; 3], [0.0; 3]));
            assert!(!view.sees([0.0; 3], [f64::INFINITY, 0.0, 0.0]));
        }
    }
}
