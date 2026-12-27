//! 🧊️ Parametric primitives, centred on the origin with Y up and unwrapped for painting.

use super::{positive, MeshFault, MAXIMUM_FACES};
use semio_framework_3d_mesh_document::HalfedgeMesh;
use semio_framework_3d_mesh_reconstruction::{MeshImportJob, MeshPrimitiveKind};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// 🧊️ Primitive family.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrimitiveKind {
    #[default]
    Box,
    Plane,
    Cylinder,
    Cone,
    Sphere,
    IcoSphere,
    Torus,
    Pyramid,
    Wedge,
    Stairs,
    Tube,
}

impl PrimitiveKind {
    pub const ALL: [Self; 11] = [Self::Box, Self::Plane, Self::Cylinder, Self::Cone, Self::Sphere, Self::IcoSphere, Self::Torus, Self::Pyramid, Self::Wedge, Self::Stairs, Self::Tube];

    /// 🔖️ Stable language-neutral name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Plane => "plane",
            Self::Cylinder => "cylinder",
            Self::Cone => "cone",
            Self::Sphere => "sphere",
            Self::IcoSphere => "ico_sphere",
            Self::Torus => "torus",
            Self::Pyramid => "pyramid",
            Self::Wedge => "wedge",
            Self::Stairs => "stairs",
            Self::Tube => "tube",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// 📐️ Extents (`width` x, `height` y, `depth` z), `radius`, the second radius of torus and tube, and the two resolutions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimitiveParams {
    pub kind: PrimitiveKind,
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    pub radius: f32,
    pub inner_radius: f32,
    pub segments: u32,
    pub rings: u32,
}

impl PrimitiveParams {
    /// 🆕️ The default size and resolution of a kind.
    pub fn of(kind: PrimitiveKind) -> Self {
        let base = Self { kind, width: 1.0, height: 1.0, depth: 1.0, radius: 0.5, inner_radius: 0.15, segments: 12, rings: 1 };
        match kind {
            PrimitiveKind::Plane => Self { width: 2.0, depth: 2.0, segments: 1, ..base },
            PrimitiveKind::Box => Self { segments: 1, ..base },
            PrimitiveKind::Sphere => Self { segments: 16, rings: 8, ..base },
            PrimitiveKind::Torus => Self { segments: 24, rings: 8, ..base },
            PrimitiveKind::Tube => Self { inner_radius: 0.35, ..base },
            PrimitiveKind::Pyramid => Self { segments: 4, ..base },
            PrimitiveKind::Stairs => Self { segments: 4, ..base },
            PrimitiveKind::IcoSphere => Self { segments: 1, ..base },
            _ => base,
        }
    }
}

impl Default for PrimitiveParams {
    fn default() -> Self {
        Self::of(PrimitiveKind::Box)
    }
}

#[derive(Default)]
struct Builder {
    points: Vec<[f32; 3]>,
    faces: Vec<Vec<u32>>,
    held: HashMap<[i64; 3], u32>,
}

impl Builder {
    fn point(&mut self, point: [f32; 3]) -> u32 {
        let next = self.points.len() as u32;
        let index = *self.held.entry(point.map(|c| (f64::from(c) * 1e5).round() as i64)).or_insert(next);
        if index == next {
            self.points.push(point);
        }
        index
    }

    fn face(&mut self, points: &[[f32; 3]]) {
        let mut face: Vec<u32> = points.iter().map(|&p| self.point(p)).collect();
        face.dedup();
        while face.len() > 1 && face.first() == face.last() {
            face.pop();
        }
        if face.len() >= 3 {
            self.faces.push(face);
        }
    }
}

fn circle(radius: f32, y: f32, i: u32, segments: u32) -> [f32; 3] {
    let angle = TAU * (i % segments) as f32 / segments as f32;
    [radius * angle.cos(), y, -radius * angle.sin()]
}

fn cuboid(b: &mut Builder, width: f32, height: f32, depth: f32, segments: u32) {
    let half = [width * 0.5, height * 0.5, depth * 0.5];
    let sides: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ];
    for (normal, right, up) in sides {
        let at = |i: u32, j: u32| {
            let (u, v) = (2.0 * i as f32 / segments as f32 - 1.0, 2.0 * j as f32 / segments as f32 - 1.0);
            std::array::from_fn(|k| (normal[k] + right[k] * u + up[k] * v) * half[k])
        };
        for i in 0..segments {
            for j in 0..segments {
                b.face(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
    }
}

/// 🧊️ Builds a primitive.
pub fn primitive(p: &PrimitiveParams) -> Result<HalfedgeMesh, MeshFault> {
    for value in [p.width, p.height, p.depth, p.radius] {
        positive(value)?;
    }
    let (segments, rings) = (p.segments, p.rings);
    let minimum = match p.kind {
        PrimitiveKind::Box | PrimitiveKind::Plane | PrimitiveKind::Stairs => 1,
        PrimitiveKind::IcoSphere => 0,
        PrimitiveKind::Wedge => 0,
        _ => 3,
    };
    if segments < minimum || segments > 256 || rings > 256 {
        return Err(MeshFault::InvalidParameter);
    }
    if matches!(p.kind, PrimitiveKind::Box | PrimitiveKind::Plane) && segments > 64 || p.kind == PrimitiveKind::IcoSphere && segments > 5 {
        return Err(MeshFault::TooLarge);
    }
    if segments as usize * rings.max(1) as usize > MAXIMUM_FACES {
        return Err(MeshFault::TooLarge);
    }
    let mut b = Builder::default();
    let (top, bottom) = (p.height * 0.5, -p.height * 0.5);
    match p.kind {
        PrimitiveKind::Box => cuboid(&mut b, p.width, p.height, p.depth, segments),
        PrimitiveKind::Plane => {
            let at = |i: u32, j: u32| [p.width * (i as f32 / segments as f32 - 0.5), 0.0, p.depth * (0.5 - j as f32 / segments as f32)];
            for i in 0..segments {
                for j in 0..segments {
                    b.face(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
        PrimitiveKind::Cylinder => {
            for i in 0..segments {
                b.face(&[circle(p.radius, bottom, i, segments), circle(p.radius, bottom, i + 1, segments), circle(p.radius, top, i + 1, segments), circle(p.radius, top, i, segments)]);
            }
            b.face(&(0..segments).map(|i| circle(p.radius, top, i, segments)).collect::<Vec<_>>());
            b.face(&(0..segments).rev().map(|i| circle(p.radius, bottom, i, segments)).collect::<Vec<_>>());
        }
        PrimitiveKind::Cone | PrimitiveKind::Pyramid => {
            for i in 0..segments {
                b.face(&[circle(p.radius, bottom, i, segments), circle(p.radius, bottom, i + 1, segments), [0.0, top, 0.0]]);
            }
            b.face(&(0..segments).rev().map(|i| circle(p.radius, bottom, i, segments)).collect::<Vec<_>>());
        }
        PrimitiveKind::Sphere => {
            if rings < 2 {
                return Err(MeshFault::InvalidParameter);
            }
            let at = |i: u32, j: u32| {
                if j == 0 {
                    return [0.0, -p.radius, 0.0];
                }
                if j == rings {
                    return [0.0, p.radius, 0.0];
                }
                let polar = PI * (1.0 - j as f32 / rings as f32);
                circle(p.radius * polar.sin(), p.radius * polar.cos(), i, segments)
            };
            for i in 0..segments {
                for j in 0..rings {
                    b.face(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
        PrimitiveKind::IcoSphere => return ico_sphere(p.radius, segments).and_then(unwrapped),
        PrimitiveKind::Torus => {
            positive(p.inner_radius)?;
            if rings < 3 || p.inner_radius >= p.radius {
                return Err(MeshFault::InvalidParameter);
            }
            let at = |i: u32, j: u32| {
                let tube = TAU * (j % rings) as f32 / rings as f32;
                circle(p.radius + p.inner_radius * tube.cos(), p.inner_radius * tube.sin(), i, segments)
            };
            for i in 0..segments {
                for j in 0..rings {
                    b.face(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
        PrimitiveKind::Tube => {
            positive(p.inner_radius)?;
            if p.inner_radius >= p.radius {
                return Err(MeshFault::InvalidParameter);
            }
            for i in 0..segments {
                let [a, c] = [i, i + 1];
                let outer = |k: u32, y: f32| circle(p.radius, y, k, segments);
                let inner = |k: u32, y: f32| circle(p.inner_radius, y, k, segments);
                b.face(&[outer(a, bottom), outer(c, bottom), outer(c, top), outer(a, top)]);
                b.face(&[inner(c, bottom), inner(a, bottom), inner(a, top), inner(c, top)]);
                b.face(&[outer(a, top), outer(c, top), inner(c, top), inner(a, top)]);
                b.face(&[inner(a, bottom), inner(c, bottom), outer(c, bottom), outer(a, bottom)]);
            }
        }
        PrimitiveKind::Wedge => {
            let (x, z) = (p.width * 0.5, p.depth * 0.5);
            let corners = [[-x, bottom, z], [x, bottom, z], [x, bottom, -z], [-x, bottom, -z], [-x, top, -z], [x, top, -z]];
            for face in [&[0usize, 3, 2, 1][..], &[0, 1, 5, 4], &[3, 4, 5, 2], &[0, 4, 3], &[1, 2, 5]] {
                b.face(&face.iter().map(|&i| corners[i]).collect::<Vec<_>>());
            }
        }
        PrimitiveKind::Stairs => {
            let (x, steps) = (p.width * 0.5, segments);
            let z = |i: u32| p.depth * (0.5 - i as f32 / steps as f32);
            let y = |i: u32| bottom + p.height * i as f32 / steps as f32;
            let mut profile = vec![[0.0, y(0), z(0)]];
            for i in 0..steps {
                profile.push([0.0, y(i + 1), z(i)]);
                profile.push([0.0, y(i + 1), z(i + 1)]);
            }
            profile.push([0.0, y(0), z(steps)]);
            let at = |side: f32, point: [f32; 3]| [side, point[1], point[2]];
            for k in 0..profile.len() {
                let (a, c) = (profile[k], profile[(k + 1) % profile.len()]);
                b.face(&[at(-x, a), at(x, a), at(x, c), at(-x, c)]);
            }
            b.face(&profile.iter().map(|&point| at(x, point)).rev().collect::<Vec<_>>());
            b.face(&profile.iter().map(|&point| at(-x, point)).collect::<Vec<_>>());
        }
    }
    HalfedgeMesh::from_faces(&b.points, &b.faces).map_err(|_| MeshFault::Degenerate).and_then(unwrapped)
}

/// 🌐️ Drives the retained import producer of the closed icosphere family to its completed mesh.
fn ico_sphere(radius: f32, subdivisions: u32) -> Result<HalfedgeMesh, MeshFault> {
    let (mut job, _) = MeshImportJob::primitive(MeshPrimitiveKind::IcoSphere, [radius, 0.0, 0.0], subdivisions).map_err(|_| MeshFault::InvalidParameter)?;
    loop {
        if let Some(mesh) = job.advance().map_err(|_| MeshFault::InvalidParameter)? {
            return Ok(mesh);
        }
    }
}

fn unwrapped(mut mesh: HalfedgeMesh) -> Result<HalfedgeMesh, MeshFault> {
    mesh.unwrap_uv().map_err(|_| MeshFault::Degenerate)?;
    Ok(mesh)
}
