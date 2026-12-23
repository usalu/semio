//! 🫥️ Which points of a surface the eye sees, for marquee selection of visible components only, the twin of React's
//! `worldOcclusionV1`; both pass `🌐️World3dHost/🧫️fixtures/🫥️occlusion.json`.

use ui_scene::math::Vec3;

const CELLS: usize = 48;
const TOLERANCE: f32 = 1e-4;

/// 👁️ Where rays start: a perspective eye, or the gaze of a parallel camera.
#[derive(Clone, Copy, Debug)]
pub enum WorldOcclusionView {
    Eye(Vec3),
    Direction(Vec3),
}

/// 🧱️ The triangles of one surface binned by the screen cells they cover.
pub struct WorldOcclusion {
    triangles: Vec<[Vec3; 3]>,
    cells: Vec<Vec<u32>>,
    everywhere: Vec<u32>,
    size: [f32; 2],
    view: WorldOcclusionView,
    reach: f32,
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cell(value: f32, extent: f32) -> usize {
    ((value / extent.max(1.0) * CELLS as f32).floor().max(0.0) as usize).min(CELLS - 1)
}

fn hits(origin: Vec3, ray: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
    let (first, second) = (b.sub(a), c.sub(a));
    let normal = ray.cross(second);
    let determinant = dot(first, normal);
    if determinant.abs() < 1e-12 {
        return false;
    }
    let offset = origin.sub(a);
    let u = dot(offset, normal) / determinant;
    let across = offset.cross(first);
    let v = dot(ray, across) / determinant;
    let t = dot(second, across) / determinant;
    u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 && t > TOLERANCE && t < 1.0 - TOLERANCE
}

impl WorldOcclusion {
    pub fn new(triangles: Vec<[Vec3; 3]>, project: impl Fn(Vec3) -> Option<[f32; 2]>, size: [f32; 2], view: WorldOcclusionView) -> Self {
        let mut cells = vec![Vec::new(); CELLS * CELLS];
        let mut everywhere = Vec::new();
        let mut far = 1.0_f32;
        for (index, triangle) in triangles.iter().enumerate() {
            far = triangle.iter().fold(far, |far, corner| far.max(corner.x.abs()).max(corner.y.abs()).max(corner.z.abs()));
            let screen = triangle.map(&project);
            let [Some(a), Some(b), Some(c)] = screen else {
                everywhere.push(index as u32);
                continue;
            };
            let span = |axis: usize, extent: f32| cell(a[axis].min(b[axis]).min(c[axis]), extent)..=cell(a[axis].max(b[axis]).max(c[axis]), extent);
            for row in span(1, size[1]) {
                for column in span(0, size[0]) {
                    cells[row * CELLS + column].push(index as u32);
                }
            }
        }
        Self { triangles, cells, everywhere, size, view, reach: 2.0 * far * 3.0_f32.sqrt() }
    }

    /// 👁️ Whether no triangle hides `point`, which the camera paints at `screen`.
    pub fn visible(&self, point: Vec3, screen: [f32; 2]) -> bool {
        let origin = match self.view {
            WorldOcclusionView::Eye(eye) => eye,
            WorldOcclusionView::Direction(gaze) => point.sub(gaze.normalize().scale(self.reach)),
        };
        let ray = point.sub(origin);
        let bucket = &self.cells[cell(screen[1], self.size[1]) * CELLS + cell(screen[0], self.size[0])];
        !bucket.iter().chain(&self.everywhere).any(|index| hits(origin, ray, self.triangles[*index as usize]))
    }
}
