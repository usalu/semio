//! 📐️ Placing a reconstruction in the world: real size from two points and a distance, the ground from points or from the
//! cloud, the origin, and the box that limits a reconstruction. A frame maps a reconstruction point `p` to `s·R·p + t`.

/// 📍️ A point or direction.
pub type Vec3 = [f64; 3];

/// 🌐️ A similarity transform: uniform scale, unit rotation quaternion `[x, y, z, w]` and translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Similarity {
    pub scale: f64,
    pub rotation: [f64; 4],
    pub translation: Vec3,
}

impl Default for Similarity {
    fn default() -> Self {
        Self { scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], translation: [0.0; 3] }
    }
}

/// ➕️ `a + b`.
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// ➖️ `a − b`.
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// ✖️ `a` scaled by `factor`.
pub fn scaled(a: Vec3, factor: f64) -> Vec3 {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}
/// ⚫️ Dot product.
pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// ❎️ Cross product.
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// 📏️ The unit vector along `a`, `None` for a vanishing one.
pub fn unit(a: Vec3) -> Option<Vec3> {
    let length = dot(a, a).sqrt();
    (length > 1e-12 && length.is_finite()).then(|| scaled(a, 1.0 / length))
}

/// 🔄️ `v` turned by the unit quaternion `q`.
pub fn rotate(q: [f64; 4], v: Vec3) -> Vec3 {
    let axis = [q[0], q[1], q[2]];
    let twice = scaled(cross(axis, v), 2.0);
    add(add(v, scaled(twice, q[3])), cross(axis, twice))
}

/// 🔗️ The rotation that applies `second` after `first`.
pub fn compose(second: [f64; 4], first: [f64; 4]) -> [f64; 4] {
    let (a, b) = (second, first);
    let q = [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ];
    let length = q.iter().map(|part| part * part).sum::<f64>().sqrt();
    [q[0] / length, q[1] / length, q[2] / length, q[3] / length]
}

/// 🧭️ The shortest rotation that turns direction `from` onto `to`.
pub fn rotation_between(from: Vec3, to: Vec3) -> Option<[f64; 4]> {
    let (from, to) = (unit(from)?, unit(to)?);
    let cosine = dot(from, to);
    if cosine < -1.0 + 1e-12 {
        let axis = unit(cross(from, if from[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }))?;
        return Some([axis[0], axis[1], axis[2], 0.0]);
    }
    let axis = cross(from, to);
    let q = [axis[0], axis[1], axis[2], 1.0 + cosine];
    let length = q.iter().map(|part| part * part).sum::<f64>().sqrt();
    Some([q[0] / length, q[1] / length, q[2] / length, q[3] / length])
}

impl Similarity {
    /// ➡️ A reconstruction point in the world.
    pub fn apply(&self, point: Vec3) -> Vec3 {
        add(scaled(rotate(self.rotation, point), self.scale), self.translation)
    }

    /// ⬅️ A world point in the reconstruction.
    pub fn invert(&self, point: Vec3) -> Vec3 {
        let [x, y, z, w] = self.rotation;
        scaled(rotate([-x, -y, -z, w], sub(point, self.translation)), 1.0 / self.scale)
    }

    /// 📏️ The frame in which the reconstruction points `a` and `b` are `distance` apart; `a` keeps its place.
    pub fn with_distance(&self, a: Vec3, b: Vec3, distance: f64) -> Option<Self> {
        let length = dot(sub(a, b), sub(a, b)).sqrt();
        let scale = distance / length;
        (scale.is_finite() && scale > 0.0 && length > 1e-9).then(|| Self { scale, rotation: self.rotation, translation: sub(self.apply(a), scaled(rotate(self.rotation, a), scale)) })
    }

    /// 📍️ The frame whose origin is the reconstruction point `point`.
    pub fn with_origin(&self, point: Vec3) -> Self {
        Self { translation: scaled(rotate(self.rotation, point), -self.scale), ..*self }
    }

    /// 🟫️ The frame in which the plane through `point` with normal `up` (reconstruction coordinates) is the ground
    /// `z = 0`, with `up` along +z; horizontal position of `point` keeps its place.
    pub fn with_ground(&self, point: Vec3, up: Vec3) -> Option<Self> {
        let turn = rotation_between(rotate(self.rotation, up), [0.0, 0.0, 1.0])?;
        let rotation = compose(turn, self.rotation);
        let kept = self.apply(point);
        let turned = scaled(rotate(rotation, point), self.scale);
        Some(Self { scale: self.scale, rotation, translation: [kept[0] - turned[0], kept[1] - turned[1], -turned[2]] })
    }
}

/// 🧮️ The unit eigenvector of the smallest eigenvalue of a symmetric 3×3 matrix (cyclic Jacobi).
fn smallest_eigenvector(mut m: [[f64; 3]; 3]) -> Vec3 {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if m[p][q].abs() < 1e-300 {
                continue;
            }
            let theta = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for row in &mut m {
                let (a, b) = (row[p], row[q]);
                (row[p], row[q]) = (c * a - s * b, s * a + c * b);
            }
            let (row_p, row_q) = (m[p], m[q]);
            for k in 0..3 {
                m[p][k] = c * row_p[k] - s * row_q[k];
                m[q][k] = s * row_p[k] + c * row_q[k];
            }
            for row in &mut v {
                let (a, b) = (row[p], row[q]);
                (row[p], row[q]) = (c * a - s * b, s * a + c * b);
            }
        }
    }
    let smallest = (0..3).min_by(|a, b| m[*a][*a].total_cmp(&m[*b][*b])).unwrap_or(2);
    [v[0][smallest], v[1][smallest], v[2][smallest]]
}

/// ⚖️ The least-squares plane through `points`: its centroid and unit normal.
pub fn fit_plane(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    if points.len() < 3 {
        return None;
    }
    let centre = scaled(points.iter().fold([0.0; 3], |sum, point| add(sum, *point)), 1.0 / points.len() as f64);
    let mut covariance = [[0.0; 3]; 3];
    for point in points {
        let d = sub(*point, centre);
        for i in 0..3 {
            for j in 0..3 {
                covariance[i][j] += d[i] * d[j];
            }
        }
    }
    let spread = covariance[0][0] + covariance[1][1] + covariance[2][2];
    let normal = unit(smallest_eigenvector(covariance))?;
    let farthest = points.iter().map(|point| sub(*point, centre)).max_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)))?;
    let second = points.iter().map(|point| { let across = cross(sub(*point, centre), farthest); dot(across, across) }).fold(0.0, f64::max);
    (second > spread * spread * 1e-18).then_some((centre, normal))
}

/// 🧱️ Most points the automatic searches look at; a longer cloud is sampled evenly.
const SAMPLE_LIMIT: usize = 4_096;
/// 🎲️ Planes tried by the ground search.
const GROUND_TRIALS: u64 = 512;

/// 🟫️ The ground of a cloud: the plane most points lie on with the cameras on one side of it, as a point and the unit
/// normal towards the cameras. Deterministic; `None` without a dominant plane.
pub fn ground_of(points: &[Vec3], cameras: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let stride = points.len().div_ceil(SAMPLE_LIMIT).max(1);
    let sample: Vec<Vec3> = points.iter().copied().step_by(stride).collect();
    if sample.len() < 3 {
        return None;
    }
    let (low, high) = bounds(&sample)?;
    let tolerance = 0.01 * dot(sub(high, low), sub(high, low)).sqrt();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut pick = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % sample.len() as u64) as usize
    };
    let mut best: Option<(usize, Vec3, Vec3)> = None;
    for _ in 0..GROUND_TRIALS {
        let (a, b, c) = (sample[pick()], sample[pick()], sample[pick()]);
        let Some(mut normal) = unit(cross(sub(b, a), sub(c, a))) else { continue };
        let above = cameras.iter().filter(|camera| dot(sub(**camera, a), normal) > 0.0).count();
        if above * 2 < cameras.len() {
            normal = scaled(normal, -1.0);
        }
        if cameras.iter().any(|camera| dot(sub(*camera, a), normal) <= tolerance) {
            continue;
        }
        let inliers = sample.iter().filter(|point| dot(sub(**point, a), normal).abs() <= tolerance).count();
        if best.is_none_or(|(count, ..)| inliers > count) {
            best = Some((inliers, a, normal));
        }
    }
    let (count, anchor, normal) = best?;
    if count < 3.max(sample.len() / 10) {
        return None;
    }
    let inliers: Vec<Vec3> = sample.iter().copied().filter(|point| dot(sub(*point, anchor), normal).abs() <= tolerance).collect();
    let (centre, fitted) = fit_plane(&inliers)?;
    Some((centre, if dot(fitted, normal) < 0.0 { scaled(fitted, -1.0) } else { fitted }))
}

/// 📦️ The smallest axis-aligned box of `points`.
pub fn bounds(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(mut low, mut high), point| {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
        (low, high)
    }))
}

/// ✂️ Share of the outermost points ignored at each end of each axis by the proposed region.
const OUTLIER_SHARE: f64 = 0.02;
/// 📏️ Margin of the proposed region, as a share of each edge.
const REGION_MARGIN: f64 = 0.1;

/// 🧱️ Least edge of the proposed region, as a share of its longest edge, so a flat cloud still has a volume.
const REGION_THICKNESS: f64 = 0.05;

/// 🔲️ The region proposed for a sparse cloud: its bounds without stray points, with a margin and a least thickness.
pub fn proposed_region(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    if points.len() < 4 {
        return None;
    }
    let (mut low, mut high) = ([0.0; 3], [0.0; 3]);
    for axis in 0..3 {
        let mut values: Vec<f64> = points.iter().map(|point| point[axis]).filter(|value| value.is_finite()).collect();
        values.sort_by(f64::total_cmp);
        let last = values.len().checked_sub(1)?;
        let rank = (OUTLIER_SHARE * last as f64).floor() as usize;
        let margin = (values[last - rank] - values[rank]) * REGION_MARGIN;
        low[axis] = values[rank] - margin;
        high[axis] = values[last - rank] + margin;
    }
    let longest = (0..3).map(|axis| high[axis] - low[axis]).fold(0.0, f64::max);
    for axis in 0..3 {
        let pad = (longest * REGION_THICKNESS - (high[axis] - low[axis])).max(0.0) / 2.0;
        low[axis] -= pad;
        high[axis] += pad;
    }
    (longest > 0.0).then_some((low, high))
}

/// 🔲️ The smallest axis-aligned box around the box of `half` edges turned by `rotation` about `center`.
pub fn enclosing_box(center: Vec3, rotation: [f64; 4], half: Vec3) -> (Vec3, Vec3) {
    let mut reach = [0.0; 3];
    for (axis, extent) in half.iter().enumerate() {
        let mut edge = [0.0; 3];
        edge[axis] = *extent;
        let turned = rotate(rotation, edge);
        for (sum, part) in reach.iter_mut().zip(turned) {
            *sum += part.abs();
        }
    }
    (sub(center, reach), add(center, reach))
}

/// 🎯️ Whether `point` lies inside the turned box.
pub fn inside_box(center: Vec3, rotation: [f64; 4], half: Vec3, point: Vec3) -> bool {
    let [x, y, z, w] = rotation;
    let local = rotate([-x, -y, -z, w], sub(point, center));
    (0..3).all(|axis| local[axis].abs() <= half[axis])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
