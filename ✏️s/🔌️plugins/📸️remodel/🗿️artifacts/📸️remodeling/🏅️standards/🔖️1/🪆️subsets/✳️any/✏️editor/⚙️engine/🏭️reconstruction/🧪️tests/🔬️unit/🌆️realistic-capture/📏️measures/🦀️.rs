//! 📏️ Measures of a reconstruction against the true scene: camera alignment, mesh topology, surface accuracy and
//! completeness, texture quality and comparison renders. See [`super`].

use super::camera_path::Camera;
use super::photo_effects::{render, Lens};
use super::scene::{add, cross, dot, length, normalize, scale, sub, Scene, V};
use super::{remodeling_camera, remodeling_image};
use std::collections::HashMap;

/// 📐️ Distance, as a share of the object extent, within which a true surface sample counts as reconstructed.
const COMPLETE_SHARE: f64 = 0.01;
/// 📐️ Distance, as a share of the object extent, beyond which mesh area counts as spurious.
const SPURIOUS_SHARE: f64 = 0.03;
/// 📐️ Spacing of the true surface samples as a share of the object extent.
const TRUTH_SHARE: f64 = 0.012;
/// 📐️ Spacing of the mesh samples as a share of the object extent, so completeness is judged to half its distance.
const MESH_SAMPLE_SHARE: f64 = 0.0045;
/// 🧮️ Most mesh samples; a larger mesh is sampled more coarsely.
const MESH_SAMPLES_MAX: f64 = 1_200_000.0;
/// 🧮️ Most samples whose texture colour is compared with the true albedo.
const COLOUR_SAMPLES_MAX: usize = 20_000;
/// 👁️ Photos that must see a true surface sample before it has to be reconstructed.
const SEEN_BY: usize = 3;
/// 🌑️ A texel darker than this in every channel was never painted.
const UNPAINTED_BELOW: f64 = 8.0;
/// 🖼️ Size of one comparison render.
const VIEW: (u32, u32) = (640, 480);
const BACKGROUND: [u8; 3] = [35, 35, 40];

/// 🔁️ Eigenvalues and eigenvectors (columns) of a symmetric matrix by Jacobi rotations.
fn jacobi<const N: usize>(mut a: [[f64; N]; N]) -> ([f64; N], [[f64; N]; N]) {
    let mut v: [[f64; N]; N] = std::array::from_fn(|r| std::array::from_fn(|c| f64::from(u8::from(r == c))));
    for _ in 0..64 {
        for p in 0..N {
            for q in p + 1..N {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in &mut a {
                    let (x, y) = (row[p], row[q]);
                    (row[p], row[q]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..N {
                    let (x, y) = (a[p][k], a[q][k]);
                    (a[p][k], a[q][k]) = (c * x - s * y, s * x + c * y);
                }
                for row in &mut v {
                    let (x, y) = (row[p], row[q]);
                    (row[p], row[q]) = (c * x - s * y, s * x + c * y);
                }
            }
        }
    }
    (std::array::from_fn(|k| a[k][k]), v)
}

/// 🧭️ The rotation (as rows) that best turns each first vector onto its second.
/// <https://doi.org/10.1364/JOSAA.4.000629>
pub(super) fn best_rotation(pairs: impl Iterator<Item = (V, V)>) -> [V; 3] {
    let mut s = [[0.0; 3]; 3];
    for (from, to) in pairs {
        for a in 0..3 {
            for b in 0..3 {
                s[a][b] += from[a] * to[b];
            }
        }
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    let (values, vectors) = jacobi([[xx + yy + zz, yz - zy, zx - xz, xy - yx], [yz - zy, xx - yy - zz, xy + yx, zx + xz], [zx - xz, xy + yx, -xx + yy - zz, yz + zy], [xy - yx, zx + xz, yz + zy, -xx - yy + zz]]);
    let best = (0..4).max_by(|&a, &b| values[a].total_cmp(&values[b])).unwrap_or(0);
    let [w, x, y, z]: [f64; 4] = std::array::from_fn(|row| vectors[row][best]);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// 🔗️ The similarity that carries the estimated frame into the true one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Alignment {
    pub(super) scale: f64,
    pub(super) rotation: [V; 3],
    pub(super) translation: V,
}

impl Alignment {
    pub(super) fn rotate(&self, v: V) -> V {
        std::array::from_fn(|k| dot(self.rotation[k], v))
    }

    pub(super) fn apply(&self, p: V) -> V {
        add(scale(self.rotate(p), self.scale), self.translation)
    }
}

/// 🔗️ Umeyama alignment of `(estimated, true)` camera centres; cameras on a line or fewer than three take the rotation
/// from their axes instead.
/// <https://doi.org/10.1109/34.88573>
pub(super) fn align(pairs: &[(Camera, Camera)]) -> Option<Alignment> {
    if pairs.len() < 2 {
        return None;
    }
    let count = pairs.len() as f64;
    let mean = |pick: fn(&(Camera, Camera)) -> V| scale(pairs.iter().map(pick).fold([0.0; 3], add), 1.0 / count);
    let (from, to) = (mean(|pair| pair.0.centre), mean(|pair| pair.1.centre));
    let mut spread = [[0.0; 3]; 3];
    for (_, truth) in pairs {
        let d = sub(truth.centre, to);
        for a in 0..3 {
            for b in 0..3 {
                spread[a][b] += d[a] * d[b];
            }
        }
    }
    let (mut values, _) = jacobi(spread);
    values.sort_by(|a, b| b.total_cmp(a));
    let rotation = if pairs.len() < 3 || values[1] < 0.02 * values[0] {
        best_rotation(pairs.iter().flat_map(|(estimate, truth)| (0..3).map(move |axis| (estimate.rows[axis], truth.rows[axis]))))
    } else {
        best_rotation(pairs.iter().map(|(estimate, truth)| (sub(estimate.centre, from), sub(truth.centre, to))))
    };
    let turned = Alignment { scale: 1.0, rotation, translation: [0.0; 3] };
    let (mut along, mut square) = (0.0, 0.0);
    for (estimate, truth) in pairs {
        let d = sub(estimate.centre, from);
        along += dot(sub(truth.centre, to), turned.rotate(d));
        square += dot(d, d);
    }
    if square <= 0.0 || along <= 0.0 {
        return None;
    }
    let factor = along / square;
    Some(Alignment { scale: factor, rotation, translation: sub(to, scale(turned.rotate(from), factor)) })
}

/// 🧭️ Rotation error in degrees and centre distance of every aligned camera.
pub(super) fn camera_errors(alignment: &Alignment, pairs: &[(Camera, Camera)]) -> Vec<(f64, f64)> {
    pairs
        .iter()
        .map(|(estimate, truth)| {
            let trace: f64 = (0..3).map(|axis| dot(alignment.rotate(estimate.rows[axis]), truth.rows[axis])).sum();
            (((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees(), length(sub(alignment.apply(estimate.centre), truth.centre)))
        })
        .collect()
}

/// 🔺️ The result mesh in the true frame.
pub(super) struct Mesh {
    pub(super) positions: Vec<V>,
    pub(super) uvs: Vec<[f64; 2]>,
    pub(super) triangles: Vec<[usize; 3]>,
    pub(super) texture: Option<remodeling_image::ImageRgba8>,
}

impl Mesh {
    fn area(&self, t: [usize; 3]) -> f64 {
        0.5 * length(cross(sub(self.positions[t[1]], self.positions[t[0]]), sub(self.positions[t[2]], self.positions[t[0]])))
    }

    /// 🎨️ Texture colour in `0..255` at a texture coordinate with `v` upwards, as the engine writes it.
    fn texel(&self, uv: [f64; 2]) -> Option<V> {
        let texture = self.texture.as_ref()?;
        let rgb = texture.sample_rgb((uv[0] * f64::from(texture.width) - 0.5) as f32, ((1.0 - uv[1]) * f64::from(texture.height) - 0.5) as f32);
        Some(std::array::from_fn(|c| f64::from(rgb[c]) * 255.0))
    }

    fn uv(&self, t: [usize; 3], bary: V) -> [f64; 2] {
        std::array::from_fn(|k| (0..3).map(|c| bary[c] * self.uvs.get(t[c]).map_or(0.0, |uv| uv[k])).sum())
    }

    fn point(&self, t: [usize; 3], bary: V) -> V {
        (0..3).fold([0.0; 3], |sum, c| add(sum, scale(self.positions[t[c]], bary[c])))
    }
}

fn find(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn join(parent: &mut [usize], a: usize, b: usize) {
    let (a, b) = (find(parent, a), find(parent, b));
    parent[a] = b;
}

/// 🕸️ Counts of the mesh welded by position.
pub(super) struct Topology {
    pub(super) vertices: usize,
    pub(super) triangles: usize,
    pub(super) components: usize,
    pub(super) boundary_edges: usize,
    pub(super) non_manifold_edges: usize,
    pub(super) holes: usize,
    /// 🪡️ Welded edge to the triangles on it.
    edges: HashMap<(usize, usize), Vec<usize>>,
    welded: Vec<usize>,
}

pub(super) fn topology(mesh: &Mesh) -> Topology {
    let mut seen: HashMap<[u64; 3], usize> = HashMap::new();
    let welded: Vec<usize> = mesh.positions.iter().enumerate().map(|(index, p)| *seen.entry(p.map(f64::to_bits)).or_insert(index)).collect();
    let mut parent: Vec<usize> = (0..mesh.positions.len()).collect();
    let mut edges: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (index, t) in mesh.triangles.iter().enumerate() {
        let w = t.map(|corner| welded[corner]);
        if w[0] == w[1] || w[1] == w[2] || w[0] == w[2] {
            continue;
        }
        join(&mut parent, w[0], w[1]);
        join(&mut parent, w[1], w[2]);
        for side in 0..3 {
            let (a, b) = (w[side], w[(side + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push(index);
        }
    }
    let used: std::collections::HashSet<usize> = edges.keys().flat_map(|&(a, b)| [a, b]).collect();
    let components = used.iter().map(|&vertex| find(&mut parent, vertex)).collect::<std::collections::HashSet<_>>().len();
    let mut rim: Vec<usize> = (0..mesh.positions.len()).collect();
    let (mut boundary_edges, mut non_manifold_edges) = (0, 0);
    for (&(a, b), uses) in &edges {
        if uses.len() == 1 {
            boundary_edges += 1;
            join(&mut rim, a, b);
        } else if uses.len() > 2 {
            non_manifold_edges += 1;
        }
    }
    let holes = edges.iter().filter(|(_, uses)| uses.len() == 1).map(|(&(a, _), _)| find(&mut rim, a)).collect::<std::collections::HashSet<_>>().len();
    Topology { vertices: used.len(), triangles: mesh.triangles.len(), components, boundary_edges, non_manifold_edges, holes, edges, welded }
}

/// 📍️ One area-weighted sample of the mesh.
#[derive(Clone, Copy)]
struct Sample {
    point: V,
    area: f64,
    triangle: usize,
    bary: V,
}

/// 📍️ Cuts every triangle into equal parts no longer than `spacing` and samples each part's centre.
fn mesh_samples(mesh: &Mesh, extent: f64) -> Vec<Sample> {
    let total: f64 = mesh.triangles.iter().map(|&t| mesh.area(t)).sum();
    let spacing = (MESH_SAMPLE_SHARE * extent).max((total / MESH_SAMPLES_MAX * 2.0).sqrt());
    let mut samples = Vec::new();
    for (triangle, &t) in mesh.triangles.iter().enumerate() {
        let longest = (0..3).map(|side| length(sub(mesh.positions[t[side]], mesh.positions[t[(side + 1) % 3]]))).fold(0.0, f64::max);
        let parts = (longest / spacing).ceil().clamp(1.0, 256.0) as usize;
        let area = mesh.area(t) / (parts * parts) as f64;
        for row in 0..parts {
            for column in 0..parts - row {
                for upper in [false, true] {
                    if upper && column + row + 1 >= parts {
                        continue;
                    }
                    let third = if upper { 2.0 / 3.0 } else { 1.0 / 3.0 };
                    let (a, b) = ((column as f64 + third) / parts as f64, (row as f64 + third) / parts as f64);
                    let bary = [1.0 - a - b, a, b];
                    samples.push(Sample { point: mesh.point(t, bary), area, triangle, bary });
                }
            }
        }
    }
    samples
}

fn weighted_quantile(sorted: &[(f64, f64)], share: f64) -> f64 {
    let total: f64 = sorted.iter().map(|entry| entry.1).sum();
    let mut reached = 0.0;
    for &(value, weight) in sorted {
        reached += weight;
        if reached >= share * total {
            return value;
        }
    }
    sorted.last().map_or(0.0, |entry| entry.0)
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// 🎯️ True surface samples of the target that at least [`SEEN_BY`] cameras see.
fn visible_truth(scene: &Scene, cameras: &[Camera], intrinsics: &remodeling_camera::Intrinsics, size: (u32, u32), extent: f64) -> Vec<V> {
    let cell = TRUTH_SHARE * extent;
    let mut samples: Vec<(V, V)> = Vec::new();
    for body in scene.bodies.iter().filter(|body| body.target) {
        let steps: [usize; 3] = std::array::from_fn(|k| ((body.high[k] - body.low[k]) / cell).ceil() as usize + 1);
        for index in 0..steps[0] * steps[1] * steps[2] {
            let at = [index % steps[0], index / steps[0] % steps[1], index / (steps[0] * steps[1])];
            let mut point: V = std::array::from_fn(|k| body.low[k] + at[k] as f64 * cell);
            if body.distance(point).abs() > cell / 2.0 {
                continue;
            }
            for _ in 0..3 {
                point = sub(point, scale(body.normal(point), body.distance(point)));
            }
            samples.push((point, body.normal(point)));
        }
    }
    let seen = |&(point, normal): &(V, V)| {
        cameras
            .iter()
            .filter(|camera| {
                let local = camera.to_camera(point);
                if local[2] <= 0.0 || local[0].hypot(local[1]) > 1.5 * local[2] {
                    return false;
                }
                let inside = intrinsics.project(local).is_some_and(|p| p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= f64::from(size.0) && p[1] <= f64::from(size.1));
                let towards = sub(point, camera.centre);
                let reach = length(towards);
                inside && -dot(normal, towards) > 0.2 * reach && scene.trace(camera.centre, normalize(towards)).is_some_and(|hit| hit.t > reach - 0.004 * extent)
            })
            .take(SEEN_BY)
            .count()
            == SEEN_BY
    };
    let chunk = samples.len().div_ceil(8).max(1);
    let seen = &seen;
    std::thread::scope(|scope| {
        let parts: Vec<_> = samples.chunks(chunk).map(|part| scope.spawn(move || part.iter().filter(|sample| seen(sample)).map(|sample| sample.0).collect::<Vec<V>>())).collect();
        parts.into_iter().flat_map(|part| part.join().expect("visibility thread")).collect()
    })
}

/// 📏️ Accuracy and coverage of the mesh, distances as shares of the object extent.
pub(super) struct Surface {
    pub(super) error_median: f64,
    pub(super) error_p90: f64,
    pub(super) spurious_share: f64,
    pub(super) completeness: f64,
    pub(super) truth_samples: usize,
}

pub(super) fn surface(mesh: &Mesh, scene: &Scene, cameras: &[Camera], intrinsics: &remodeling_camera::Intrinsics, size: (u32, u32), extent: f64) -> Surface {
    let samples = mesh_samples(mesh, extent);
    let chunk = samples.len().div_ceil(8).max(1);
    let mut distances: Vec<(f64, f64)> = std::thread::scope(|scope| {
        let parts: Vec<_> = samples.chunks(chunk).map(|part| scope.spawn(move || part.iter().map(|sample| (scene.surface(sample.point).0 / extent, sample.area)).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|part| part.join().expect("distance thread")).collect()
    });
    distances.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = distances.iter().map(|entry| entry.1).sum();
    let spurious: f64 = distances.iter().filter(|entry| entry.0 > SPURIOUS_SHARE).map(|entry| entry.1).sum();
    let reach = COMPLETE_SHARE * extent;
    let key = |p: V| p.map(|c| (c / reach).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<V>> = HashMap::new();
    for sample in &samples {
        grid.entry(key(sample.point)).or_default().push(sample.point);
    }
    let truth = visible_truth(scene, cameras, intrinsics, size, extent);
    let covered = truth
        .iter()
        .filter(|&&p| {
            let home = key(p);
            (0..27).any(|n| grid.get(&[home[0] + n % 3 - 1, home[1] + n / 3 % 3 - 1, home[2] + n / 9 - 1]).is_some_and(|cell| cell.iter().any(|&q| length(sub(p, q)) <= reach)))
        })
        .count();
    Surface { error_median: weighted_quantile(&distances, 0.5), error_p90: weighted_quantile(&distances, 0.9), spurious_share: if total > 0.0 { spurious / total } else { 0.0 }, completeness: covered as f64 / truth.len().max(1) as f64, truth_samples: truth.len() }
}

/// 🎨️ What the baked texture gets right.
pub(super) struct Texture {
    pub(super) colour_error: f64,
    pub(super) seam_contrast: f64,
    pub(super) inside_contrast: f64,
    pub(super) untextured_share: f64,
}

pub(super) fn texture(mesh: &Mesh, topology: &Topology, scene: &Scene, extent: f64) -> Option<Texture> {
    mesh.texture.as_ref()?;
    if mesh.uvs.len() != mesh.positions.len() {
        return None;
    }
    let dark = |colour: V| colour.iter().all(|&c| c < UNPAINTED_BELOW);
    let (mut unpainted, mut total) = (0.0, 0.0);
    for &t in &mesh.triangles {
        let area = mesh.area(t);
        total += area;
        let probes = [[1.0 / 3.0; 3], [0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.2, 0.2, 0.6]];
        if probes.iter().all(|&bary| mesh.texel(mesh.uv(t, bary)).is_some_and(dark)) {
            unpainted += area;
        }
    }
    let samples = mesh_samples(mesh, extent);
    let stride = samples.len().div_ceil(COLOUR_SAMPLES_MAX).max(1);
    let pairs: Vec<(V, V)> = samples
        .iter()
        .step_by(stride)
        .filter(|sample| scene.surface(sample.point).0 <= SPURIOUS_SHARE * extent)
        .filter_map(|sample| {
            let colour = mesh.texel(mesh.uv(mesh.triangles[sample.triangle], sample.bary))?;
            (!dark(colour)).then(|| (colour, scene.albedo_near(sample.point)))
        })
        .collect();
    let gain: V = std::array::from_fn(|c| pairs.iter().map(|(s, a)| s[c] * a[c]).sum::<f64>() / pairs.iter().map(|(s, _)| s[c] * s[c]).sum::<f64>().max(1.0));
    let mut errors: Vec<f64> = pairs.iter().map(|(s, a)| (0..3).map(|c| (gain[c] * s[c] - a[c]).abs()).sum::<f64>() / 3.0).collect();
    let (mut steps, mut counts) = ([0.0; 2], [0usize; 2]);
    for (&(a, b), uses) in &topology.edges {
        let [first, second] = uses[..] else { continue };
        let side = |index: usize| {
            let t = mesh.triangles[index];
            let corner = |vertex: usize| (0..3).find(|&c| topology.welded[t[c]] == vertex).unwrap_or(0);
            let (i, j) = (corner(a), corner(b));
            (t, i, j, 3 - i - j)
        };
        let ((s, i, j, k), (u, l, m, n)) = (side(first), side(second));
        let apart = |x: usize, y: usize| (mesh.uvs[x][0] - mesh.uvs[y][0]).abs() + (mesh.uvs[x][1] - mesh.uvs[y][1]).abs() > 1e-6;
        let seam = usize::from(apart(s[i], u[l]) || apart(s[j], u[m]));
        for along in [0.25, 0.5, 0.75] {
            let colour = |t: [usize; 3], from: usize, to: usize, third: usize| {
                let mut bary = [0.0; 3];
                (bary[from], bary[to], bary[third]) = (0.9 * (1.0 - along), 0.9 * along, 0.1);
                mesh.texel(mesh.uv(t, bary))
            };
            let (Some(x), Some(y)) = (colour(s, i, j, k), colour(u, l, m, n)) else { continue };
            if dark(x) || dark(y) {
                continue;
            }
            steps[seam] += (0..3).map(|c| (x[c] - y[c]).abs()).sum::<f64>() / 3.0;
            counts[seam] += 1;
        }
    }
    Some(Texture { colour_error: median(&mut errors), seam_contrast: steps[1] / counts[1].max(1) as f64, inside_contrast: steps[0] / counts[0].max(1) as f64, untextured_share: if total > 0.0 { unpainted / total } else { 0.0 } })
}

/// 🖌️ A z-buffer rasteriser of the textured mesh with perspective-correct texture coordinates.
fn rasterise(mesh: &Mesh, camera: &Camera, focal: f64) -> (remodeling_image::ImageRgba8, Vec<bool>) {
    let (width, height) = (VIEW.0 as usize, VIEW.1 as usize);
    let mut image = remodeling_image::ImageRgba8::new(VIEW.0, VIEW.1);
    for pixel in image.data.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[BACKGROUND[0], BACKGROUND[1], BACKGROUND[2], 255]);
    }
    let mut depth = vec![f64::INFINITY; width * height];
    for &t in &mesh.triangles {
        let local = t.map(|corner| camera.to_camera(mesh.positions[corner]));
        if local.iter().any(|p| p[2] < 0.05) {
            continue;
        }
        let screen = local.map(|p| [focal * p[0] / p[2] + width as f64 / 2.0, focal * p[1] / p[2] + height as f64 / 2.0]);
        let edge = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let whole = edge(screen[0], screen[1], screen[2]);
        if whole.abs() < 1e-12 {
            continue;
        }
        let low: [usize; 2] = std::array::from_fn(|k| screen.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize);
        let high: [usize; 2] = std::array::from_fn(|k| screen.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max).ceil().max(0.0) as usize);
        for y in low[1]..high[1].min(height) {
            for x in low[0]..high[0].min(width) {
                let p = [x as f64 + 0.5, y as f64 + 0.5];
                let w = [edge(screen[1], screen[2], p) / whole, edge(screen[2], screen[0], p) / whole, edge(screen[0], screen[1], p) / whole];
                if w.iter().any(|&value| value < 0.0) {
                    continue;
                }
                let inverse: f64 = (0..3).map(|c| w[c] / local[c][2]).sum();
                let z = 1.0 / inverse;
                if z >= depth[y * width + x] {
                    continue;
                }
                depth[y * width + x] = z;
                let bary: V = std::array::from_fn(|c| w[c] / local[c][2] * z);
                let colour = if mesh.uvs.len() == mesh.positions.len() { mesh.texel(mesh.uv(t, bary)) } else { None }.unwrap_or([160.0; 3]);
                for c in 0..3 {
                    image.data[(y * width + x) * 4 + c] = colour[c].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    let covered = depth.iter().map(|z| z.is_finite()).collect();
    (image, covered)
}

fn gradient_energy(image: &remodeling_image::ImageRgba8, mask: &[bool]) -> f64 {
    let width = image.width as usize;
    let grey = |index: usize| 0.299 * f64::from(image.data[index * 4]) + 0.587 * f64::from(image.data[index * 4 + 1]) + 0.114 * f64::from(image.data[index * 4 + 2]);
    let mut sum = 0.0;
    for y in 1..image.height as usize - 1 {
        for x in 1..width - 1 {
            let at = y * width + x;
            if [at, at - 1, at + 1, at - width, at + width].iter().all(|&index| mask[index]) {
                sum += (grey(at + 1) - grey(at - 1)).hypot(grey(at + width) - grey(at - width));
            }
        }
    }
    sum
}

/// 🖼️ Three views between true cameras: the truth on the left, the textured result on the right, one row each, and the
/// gradient energy of the result over that of the truth where both show the object.
pub(super) fn compare(mesh: &Mesh, scene: &Scene, cameras: &[Camera], extent: f64) -> (remodeling_image::ImageRgba8, f64) {
    let focal = 0.82 * f64::from(VIEW.0);
    let lens = Lens::new(remodeling_camera::Intrinsics { fx: focal, fy: focal, cx: f64::from(VIEW.0) / 2.0, cy: f64::from(VIEW.1) / 2.0, skew: 0.0, distortion: remodeling_camera::Distortion::None }, VIEW.0, VIEW.1);
    let (width, height) = (VIEW.0 as usize, VIEW.1 as usize);
    let mut sheet = remodeling_image::ImageRgba8::new(VIEW.0 * 2, VIEW.1 * 3);
    let (mut truth_energy, mut result_energy) = (0.0, 0.0);
    for (row, at) in [cameras.len() / 6, cameras.len() / 2, cameras.len() * 5 / 6].into_iter().enumerate() {
        let a = cameras[at];
        let apart = |camera: &Camera| length(sub(camera.centre, a.centre));
        let b = cameras.iter().enumerate().filter(|&(index, _)| index != at).map(|(_, camera)| *camera).min_by(|x, y| apart(x).total_cmp(&apart(y))).unwrap_or(a);
        let lift = [0.0, 0.12 * extent, 0.0];
        let mixed: [V; 3] = std::array::from_fn(|k| normalize(add(a.rows[k], b.rows[k])));
        let forward = mixed[2];
        let down = normalize(sub(mixed[1], scale(forward, dot(mixed[1], forward))));
        let view = Camera { centre: add(scale(add(a.centre, b.centre), 0.5), lift), rows: [cross(down, forward), down, forward] };
        let truth = render(scene, &lens, |_| view, 2);
        let (result, covered) = rasterise(mesh, &view, focal);
        let mask: Vec<bool> = (0..width * height)
            .map(|index| {
                let ray = lens.ray((index % width) as f64 + 0.5, (index / width) as f64 + 0.5);
                covered[index] && scene.trace(view.centre, normalize(view.to_world_direction(ray))).is_some_and(|hit| hit.body.is_some_and(|body| scene.bodies[body].target))
            })
            .collect();
        truth_energy += gradient_energy(&truth, &mask);
        result_energy += gradient_energy(&result, &mask);
        for y in 0..height {
            for (column, image) in [&truth, &result].into_iter().enumerate() {
                let to = ((row * height + y) * width * 2 + column * width) * 4;
                sheet.data[to..to + width * 4].copy_from_slice(&image.data[y * width * 4..(y + 1) * width * 4]);
            }
        }
    }
    (sheet, if truth_energy > 0.0 { result_energy / truth_energy } else { 0.0 })
}

/// 🧾️ The mesh as OBJ text with texture coordinates; the engine and the format both count `v` upwards.
pub(super) fn obj(mesh: &Mesh) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for p in &mesh.positions {
        let _ = writeln!(text, "v {:.5} {:.5} {:.5}", p[0], p[1], p[2]);
    }
    let textured = mesh.uvs.len() == mesh.positions.len();
    if textured {
        for uv in &mesh.uvs {
            let _ = writeln!(text, "vt {:.6} {:.6}", uv[0], uv[1]);
        }
    }
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|corner| corner + 1);
        let _ = if textured { writeln!(text, "f {a}/{a} {b}/{b} {c}/{c}") } else { writeln!(text, "f {a} {b} {c}") };
    }
    text
}
