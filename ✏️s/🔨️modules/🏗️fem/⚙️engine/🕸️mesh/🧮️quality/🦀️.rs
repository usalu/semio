//! 🧮️ Triangle quality, Tri6 midside promotion and Laplacian smoothing of a finished `TriMesh2`.

use super::*;
use std::collections::HashMap;

/// 🪣️ Width in degrees of one [`QualityReport::angle_histogram`] bucket.
pub const ANGLE_BUCKET_DEG: f64 = 10.0;

/// 📊️ Mesh quality: interior angle bounds and histogram, worst aspect ratio (circumradius over twice the inradius, 1 for an equilateral triangle), edge length bounds, counts, and whether every triangle is wound counter-clockwise. The volume analogue leaves the 2D-only fields at zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QualityReport {
    pub min_angle_deg: f64,
    pub max_angle_deg: f64,
    pub min_jacobian_sign_positive: bool,
    pub element_count: usize,
    pub node_count: usize,
    pub max_aspect_ratio: f64,
    pub min_edge: f64,
    pub max_edge: f64,
    pub angle_histogram: [u32; 18],
}

/// 📐️ Interior angle in degrees at `p` between the edges to `prev` and `next`.
pub(super) fn corner_angle(prev: [f64; 2], p: [f64; 2], next: [f64; 2]) -> f64 {
    let (v1, v2) = ([prev[0] - p[0], prev[1] - p[1]], [next[0] - p[0], next[1] - p[1]]);
    let cosine = (v1[0] * v2[0] + v1[1] * v2[1]) / ((v1[0] * v1[0] + v1[1] * v1[1]).sqrt() * (v2[0] * v2[0] + v2[1] * v2[1]).sqrt());
    cosine.clamp(-1.0, 1.0).acos().to_degrees()
}

fn smallest_angle(p: [[f64; 2]; 3]) -> f64 {
    (0..3).map(|i| corner_angle(p[(i + 2) % 3], p[i], p[(i + 1) % 3])).fold(f64::INFINITY, f64::min)
}

fn signed_area2(p: [[f64; 2]; 3]) -> f64 {
    (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1])
}

/// 📊️ The [`QualityReport`] of a triangle mesh.
pub fn tri_mesh_quality(mesh: &TriMesh2) -> QualityReport {
    let mut report = QualityReport { min_angle_deg: f64::INFINITY, max_angle_deg: f64::NEG_INFINITY, min_jacobian_sign_positive: true, element_count: mesh.tris.len(), node_count: mesh.points.len(), min_edge: f64::INFINITY, ..QualityReport::default() };
    for tri in &mesh.tris {
        let p = tri.map(|vertex| mesh.points[vertex as usize]);
        let edges = [distance(p[1], p[2]), distance(p[2], p[0]), distance(p[0], p[1])];
        for i in 0..3 {
            let angle = corner_angle(p[(i + 2) % 3], p[i], p[(i + 1) % 3]);
            report.min_angle_deg = report.min_angle_deg.min(angle);
            report.max_angle_deg = report.max_angle_deg.max(angle);
            report.angle_histogram[((angle / ANGLE_BUCKET_DEG) as usize).min(17)] += 1;
            report.min_edge = report.min_edge.min(edges[i]);
            report.max_edge = report.max_edge.max(edges[i]);
        }
        let area2 = signed_area2(p);
        report.min_jacobian_sign_positive &= area2 > 0.0;
        let half_perimeter = 0.5 * (edges[0] + edges[1] + edges[2]);
        report.max_aspect_ratio = report.max_aspect_ratio.max(edges[0] * edges[1] * edges[2] * half_perimeter / (4.0 * area2 * area2));
    }
    if mesh.tris.is_empty() {
        report.min_angle_deg = 0.0;
        report.max_angle_deg = 0.0;
        report.min_edge = 0.0;
    }
    report
}

/// 🔺️ A quadratic-promoted triangle mesh: shared node positions (originals first, then appended midside points) plus 6-node triangles ordered `[n0, n1, n2, mid(n0,n1), mid(n1,n2), mid(n2,n0)]`.
#[derive(Clone, Debug, PartialEq)]
pub struct TriMesh2Quadratic {
    pub points: Vec<[f64; 2]>,
    pub tris6: Vec<[u32; 6]>,
}

fn mid_index(a: u32, b: u32, points: &mut Vec<[f64; 2]>, edge_mid: &mut HashMap<(u32, u32), u32>) -> u32 {
    let key = if a < b { (a, b) } else { (b, a) };
    *edge_mid.entry(key).or_insert_with(|| {
        let (pa, pb) = (points[a as usize], points[b as usize]);
        points.push([(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5]);
        (points.len() - 1) as u32
    })
}

/// 🔺️ Promotes a linear mesh to quadratic with exactly one midside node per unique edge; the original points keep their indices.
pub fn to_quadratic(mesh: &TriMesh2) -> TriMesh2Quadratic {
    let mut points = mesh.points.clone();
    let mut edge_mid = HashMap::with_capacity(mesh.tris.len() * 3 / 2 + 1);
    let mut tris6 = Vec::with_capacity(mesh.tris.len());
    for &[n0, n1, n2] in &mesh.tris {
        let (m01, m12, m20) = (mid_index(n0, n1, &mut points, &mut edge_mid), mid_index(n1, n2, &mut points, &mut edge_mid), mid_index(n2, n0, &mut points, &mut edge_mid));
        tris6.push([n0, n1, n2, m01, m12, m20]);
    }
    TriMesh2Quadratic { points, tris6 }
}

/// 🧽️ Laplacian smoothing: every vertex not in `fixed` moves to the mean of its ring `iterations` times; a move that inverts a triangle or lowers the smallest angle around the vertex is rejected, so the global minimum angle never drops.
pub(super) fn smooth_laplacian(mesh: &mut TriMesh2, fixed: &[bool], iterations: u32) {
    if iterations == 0 {
        return;
    }
    let mut offsets = vec![0usize; mesh.points.len() + 1];
    for tri in &mesh.tris {
        for &vertex in tri {
            offsets[vertex as usize + 1] += 1;
        }
    }
    for i in 0..mesh.points.len() {
        offsets[i + 1] += offsets[i];
    }
    let mut cursor = offsets.clone();
    let mut incident = vec![0u32; offsets[mesh.points.len()]];
    for (index, tri) in mesh.tris.iter().enumerate() {
        for &vertex in tri {
            incident[cursor[vertex as usize]] = index as u32;
            cursor[vertex as usize] += 1;
        }
    }
    let worst = |points: &[[f64; 2]], tris: &[[u32; 3]], ring: &[u32], vertex: usize, at: [f64; 2]| {
        let mut worst = f64::INFINITY;
        for &t in ring {
            let mut p = tris[t as usize].map(|v| points[v as usize]);
            for (slot, &v) in tris[t as usize].iter().enumerate() {
                if v as usize == vertex {
                    p[slot] = at;
                }
            }
            if signed_area2(p) <= 0.0 {
                return f64::NEG_INFINITY;
            }
            worst = worst.min(smallest_angle(p));
        }
        worst
    };
    for _ in 0..iterations {
        for vertex in 0..mesh.points.len() {
            let ring = &incident[offsets[vertex]..offsets[vertex + 1]];
            if fixed[vertex] || ring.is_empty() {
                continue;
            }
            let (mut sum, mut count) = ([0.0, 0.0], 0.0);
            for &t in ring {
                for &v in &mesh.tris[t as usize] {
                    if v as usize != vertex {
                        sum[0] += mesh.points[v as usize][0];
                        sum[1] += mesh.points[v as usize][1];
                        count += 1.0;
                    }
                }
            }
            let target = [sum[0] / count, sum[1] / count];
            let before = worst(&mesh.points, &mesh.tris, ring, vertex, mesh.points[vertex]);
            if worst(&mesh.points, &mesh.tris, ring, vertex, target) > before {
                mesh.points[vertex] = target;
            }
        }
    }
}
