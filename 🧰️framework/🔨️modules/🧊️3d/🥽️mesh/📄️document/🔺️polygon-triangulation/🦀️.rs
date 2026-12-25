//! 🔺️ Polygon triangulation: the vector helpers, the plane basis, the indexed polygon triangulation with holes and bridges and the face loop merge. See [`super`].

use semio_framework_3d_mesh_contract::{MeshKernelError, MeshResult, Vec3};
use semio_framework_mesh_engine::face_triangulation::{face_is_collinear, outline_defect, triangulate_face, TriangulationRefusal};

//#region Polygon
/// 🧭️ Unit Newell normal evaluated relative to the first corner in double precision.
pub fn newell_normal(positions: &[Vec3]) -> Vec3 {
    let n = positions.len();
    let Some(origin) = positions.first() else { return Vec3::ZERO; };
    let mut nx = 0.0f64;
    let mut ny = 0.0f64;
    let mut nz = 0.0f64;
    for i in 0..n {
        let a = positions[i];
        let b = positions[(i + 1) % n];
        let (ax, ay, az) = (a.x() as f64 - origin.x() as f64, a.y() as f64 - origin.y() as f64, a.z() as f64 - origin.z() as f64);
        let (bx, by, bz) = (b.x() as f64 - origin.x() as f64, b.y() as f64 - origin.y() as f64, b.z() as f64 - origin.z() as f64);
        nx += (ay - by) * (az + bz);
        ny += (az - bz) * (ax + bx);
        nz += (ax - bx) * (ay + by);
    }
    let length = nx.hypot(ny).hypot(nz);
    if length == 0.0 { return Vec3::ZERO; }
    Vec3::new((nx / length) as f32, (ny / length) as f32, (nz / length) as f32)
}

pub type Vec3f64 = (f64, f64, f64);

pub fn sub3(a: Vec3f64, b: Vec3f64) -> Vec3f64 {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}

pub fn dot3(a: Vec3f64, b: Vec3f64) -> f64 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

pub fn cross3(a: Vec3f64, b: Vec3f64) -> Vec3f64 {
    (a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

pub fn length3(a: Vec3f64) -> f64 {
    dot3(a, a).sqrt()
}

pub fn normalize3(a: Vec3f64) -> Vec3f64 {
    let l = length3(a);
    if l < 1e-12 {
        return (0.0, 0.0, 0.0);
    }
    (a.0 / l, a.1 / l, a.2 / l)
}

/// 🔲️ Least-parallel-world-axis projection basis for a plane with the given unit normal.
pub fn plane_basis(normal: Vec3f64) -> (Vec3f64, Vec3f64) {
    let (nx, ny, nz) = normal;
    let reference: Vec3f64 = if nx.abs() < ny.abs() && nx.abs() < nz.abs() {
        (1.0, 0.0, 0.0)
    } else if ny.abs() < nz.abs() {
        (0.0, 1.0, 0.0)
    } else {
        (0.0, 0.0, 1.0)
    };
    let axis_u = normalize3(cross3(normal, reference));
    let axis_v = cross3(normal, axis_u);
    (axis_u, axis_v)
}

pub fn cross2(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

pub const EAR_EPSILON: f64 = 1e-14;

pub fn point_in_triangle(p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    let d1 = cross2(a, b, p);
    let d2 = cross2(b, c, p);
    let d3 = cross2(c, a, p);
    d1.min(d2).min(d3) >= -EAR_EPSILON || d1.max(d2).max(d3) <= EAR_EPSILON
}

fn refused(refusal: TriangulationRefusal) -> MeshKernelError {
    MeshKernelError::InvalidInput(refusal.messages().0.into())
}

/// 🗃️ Triangulates a planar polygon with holes, so the result covers exactly the solid region or is refused; see
/// [`triangulate_face`].
pub fn triangulate_indexed_polygon_with_holes(positions: &[[f32; 3]], outer: &[u32], holes: &[Vec<u32>]) -> MeshResult<Vec<[u32; 3]>> {
    let ring = |ids: &[u32]| ids.iter().map(|&i| positions[i as usize].map(f64::from)).collect::<Vec<_>>();
    let corners: Vec<u32> = outer.iter().chain(holes.iter().flatten()).copied().collect();
    let triangles = triangulate_face(&ring(outer), &holes.iter().map(|hole| ring(hole)).collect::<Vec<_>>()).map_err(refused)?;
    Ok(triangles.into_iter().map(|triangle| triangle.map(|corner| corners[corner as usize])).collect())
}

/// 🕸️ Deterministic ear-clipping triangulation of a simple polygon (convex or concave), given ordered 3D corner
/// positions. A polygon whose corners lie on one line has no area and is fanned; a self-intersecting polygon, or one that clipping
/// cannot cover, is refused with the text of its [`TriangulationRefusal`].
pub fn triangulate_polygon(positions: &[Vec3]) -> MeshResult<Vec<[usize; 3]>> {
    let n = positions.len();
    if n < 3 {
        return Ok(Vec::new());
    }
    if n == 3 {
        return Ok(vec![[0, 1, 2]]);
    }
    let points_f64: Vec<Vec3f64> = positions.iter().map(|p| (p.x() as f64, p.y() as f64, p.z() as f64)).collect();
    if face_is_collinear(&points_f64.iter().map(|p| [p.0, p.1, p.2]).collect::<Vec<_>>()) {
        return Ok((1..n - 1).map(|i| [0, i, i + 1]).collect());
    }
    let normal = newell_normal(positions);
    if normal.length() < 1e-8 {
        return Err(refused(TriangulationRefusal::SelfIntersecting));
    }
    let normal_f64 = normalize3((normal.x() as f64, normal.y() as f64, normal.z() as f64));
    let (axis_u, axis_v) = plane_basis(normal_f64);
    let origin = points_f64[0];
    let mut projected: Vec<(f64, f64)> = Vec::with_capacity(points_f64.len());
    for &p in &points_f64 {
        let local = sub3(p, origin);
        projected.push((dot3(local, axis_u), dot3(local, axis_v)));
    }
    let scale = projected.iter().fold(0.0f64, |scale, &(x, y)| scale.max(x.abs()).max(y.abs()));
    for point in &mut projected {
        point.0 /= scale;
        point.1 /= scale;
    }
    if let Some(refusal) = outline_defect(&projected) {
        return Err(refused(refusal));
    }
    let mut signed_area2 = 0.0f64;
    for i in 0..n {
        let a = projected[i];
        let b = projected[(i + 1) % n];
        signed_area2 += a.0 * b.1 - b.0 * a.1;
    }
    let ccw = signed_area2 > 0.0;

    let mut indices: Vec<usize> = (0..n).collect();
    let mut triangles = Vec::with_capacity(n - 2);
    while indices.len() > 3 {
        let m = indices.len();
        let mut ear_found = false;
        for i in 0..m {
            let prev = indices[(i + m - 1) % m];
            let curr = indices[i];
            let next = indices[(i + 1) % m];
            let a = projected[prev];
            let b = projected[curr];
            let c = projected[next];
            let cross = cross2(a, b, c);
            let is_convex = if ccw { cross > EAR_EPSILON } else { cross < -EAR_EPSILON };
            if !is_convex {
                continue;
            }
            let contains_other = indices.iter().any(|&k| {
                let p = projected[k];
                k != prev && k != curr && k != next && p != a && p != b && p != c && point_in_triangle(p, a, b, c)
            });
            if contains_other {
                continue;
            }
            triangles.push([prev, curr, next]);
            indices.remove(i);
            ear_found = true;
            break;
        }
        if !ear_found {
            return Err(refused(TriangulationRefusal::Stalled));
        }
    }
    triangles.push([indices[0], indices[1], indices[2]]);
    Ok(triangles)
}

//#endregion Polygon
