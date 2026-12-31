//! 🔺️ Face selection over the displayed mesh of the Model window, computed from the pointer gesture itself: the camera
//! the gesture was drawn with, the faces a rectangle, lasso or click covers (with or without the hidden ones), growing
//! and connected parts by shared corner position, and the bounded bitset the delete run reads from the window settings.

use std::collections::HashMap;

/// 🚧️ Highest number of faces one selection can name; its bitset is 32 KiB of text.
pub const FACES_MAX: usize = 1 << 17;

/// 📐️ Pixels per side of the depth picture hidden faces are judged on.
const DEPTH_SIDE: usize = 512;

/// 📏️ How far behind the depth picture a face still counts as seen, as a share of the mesh diagonal.
const DEPTH_SLACK: f64 = 0.005;

/// 👆️ Pixels a pointer may wander and still be a click.
const CLICK_PIXELS: f64 = 4.0;

/// 🩹️ Pixels around the clicked face a click still takes with it.
pub const PATCH_PIXELS: f64 = 16.0;

/// 📐️ Least cosine between the clicked face and a face of its patch: 60 degrees.
const PATCH_FACING: f64 = 0.5;

/// 🔑️ The name of one stored mesh, so a selection made on another mesh matches nothing.
pub fn mesh_key(content_id: &str) -> String {
    format!("{:016x}", content_id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)))
}

/// 🗜️ A face set as a bitset in hexadecimal, four faces per digit; `None` for a face at or beyond [`FACES_MAX`].
pub fn encode_faces(faces: &[u32]) -> Option<String> {
    let mut digits: Vec<u8> = Vec::new();
    for &face in faces {
        if face as usize >= FACES_MAX {
            return None;
        }
        let at = face as usize / 4;
        digits.resize(digits.len().max(at + 1), 0);
        digits[at] |= 1 << (face % 4);
    }
    Some(digits.into_iter().map(|digit| char::from(b"0123456789abcdef"[usize::from(digit)])).collect())
}

/// 📖️ The ascending faces [`encode_faces`] wrote; `None` for any other text.
pub fn decode_faces(text: &str) -> Option<Vec<u32>> {
    if text.len() > FACES_MAX / 4 {
        return None;
    }
    let mut faces = Vec::new();
    for (at, digit) in text.chars().enumerate() {
        let digit = digit.to_digit(16)?;
        faces.extend((0..4u32).filter(|bit| digit & (1 << bit) != 0).map(|bit| at as u32 * 4 + bit));
    }
    Some(faces)
}

/// 🧮️ How the faces a gesture covers change a selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceMerge {
    Replace,
    Add,
    Remove,
    Toggle,
}

impl FaceMerge {
    /// ⌨️ The merge the held keys ask for: Shift adds, Ctrl or Meta removes, both toggle.
    pub fn of(shift: bool, ctrl: bool) -> Self {
        match (shift, ctrl) {
            (true, true) => Self::Toggle,
            (true, false) => Self::Add,
            (false, true) => Self::Remove,
            (false, false) => Self::Replace,
        }
    }

    /// 🔀️ The ascending selection after `hits` met the ascending `selected`.
    pub fn apply(self, selected: &[u32], hits: &[u32]) -> Vec<u32> {
        use std::collections::BTreeSet;
        let (selected, hits): (BTreeSet<u32>, BTreeSet<u32>) = (selected.iter().copied().collect(), hits.iter().copied().collect());
        match self {
            Self::Replace => hits.into_iter().collect(),
            Self::Add => selected.union(&hits).copied().collect(),
            Self::Remove => selected.difference(&hits).copied().collect(),
            Self::Toggle => selected.symmetric_difference(&hits).copied().collect(),
        }
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: [f64; 3], otherwise: [f64; 3]) -> [f64; 3] {
    let length = dot(a, a).sqrt();
    if length > 1e-12 {
        a.map(|value| value / length)
    } else {
        otherwise
    }
}

/// 📷️ The camera a gesture was drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceCamera {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub orthographic: bool,
}

impl FaceCamera {
    fn forward(&self) -> [f64; 3] {
        unit(sub(self.target, self.eye), [0.0, 0.0, -1.0])
    }

    /// 🧭️ The screen's right and up directions: the axes of the plane the gesture is drawn on.
    pub fn screen_axes(&self) -> ([f64; 3], [f64; 3]) {
        let forward = self.forward();
        let right = unit(cross(forward, self.up), unit(cross(forward, [0.0, 1.0, 0.0]), [1.0, 0.0, 0.0]));
        (right, cross(right, forward))
    }

    /// 🔭️ Screen coordinates and depth of a world point; `None` behind a perspective camera.
    fn project(&self, axes: ([f64; 3], [f64; 3]), point: [f64; 3]) -> Option<[f64; 3]> {
        let offset = sub(point, self.eye);
        let depth = dot(offset, self.forward());
        if !self.orthographic && depth <= 1e-9 {
            return None;
        }
        let scale = if self.orthographic { 1.0 } else { depth };
        Some([dot(offset, axes.0) / scale, dot(offset, axes.1) / scale, depth])
    }
}

/// 🖱️ One finished pointer gesture: world points on the screen-aligned plane, the two corners of a rectangle or the path
/// of a lasso, and the world length of one pixel there.
pub struct FaceStroke<'a> {
    pub points: &'a [[f64; 3]],
    pub lasso: bool,
    pub units_per_pixel: f64,
}

fn inside(polygon: &[[f64; 2]], [x, y]: [f64; 2]) -> bool {
    let mut within = false;
    let mut previous = polygon[polygon.len() - 1];
    for &corner in polygon {
        if (corner[1] > y) != (previous[1] > y) && x < (previous[0] - corner[0]) * (y - corner[1]) / (previous[1] - corner[1]) + corner[0] {
            within = !within;
        }
        previous = corner;
    }
    within
}

fn weights(corners: [[f64; 3]; 3], [x, y]: [f64; 2]) -> Option<[f64; 3]> {
    let [a, b, c] = corners;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if area.abs() < 1e-18 {
        return None;
    }
    let second = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area;
    let third = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area;
    let first = 1.0 - second - third;
    (first >= -1e-9 && second >= -1e-9 && third >= -1e-9).then_some([first, second, third])
}

fn depth_at(corners: [[f64; 3]; 3], share: [f64; 3], orthographic: bool) -> f64 {
    if orthographic {
        (0..3).map(|at| share[at] * corners[at][2]).sum()
    } else {
        1.0 / (0..3).map(|at| share[at] / corners[at][2]).sum::<f64>()
    }
}

/// 🌑️ The nearest depth per pixel of the screen region `low..high`.
struct DepthPicture {
    low: [f64; 2],
    step: [f64; 2],
    depth: Vec<f64>,
}

impl DepthPicture {
    fn new(low: [f64; 2], high: [f64; 2], triangles: impl Iterator<Item = [[f64; 3]; 3]>, orthographic: bool) -> Self {
        let step: [f64; 2] = std::array::from_fn(|axis| ((high[axis] - low[axis]) / DEPTH_SIDE as f64).max(1e-12));
        let mut picture = Self { low, step, depth: vec![f64::INFINITY; DEPTH_SIDE * DEPTH_SIDE] };
        for corners in triangles {
            let range: [(usize, usize); 2] = std::array::from_fn(|axis| {
                let values = corners.map(|corner| (corner[axis] - low[axis]) / picture.step[axis] - 0.5);
                let first = values.iter().copied().fold(f64::INFINITY, f64::min).ceil().max(0.0);
                let last = values.iter().copied().fold(f64::NEG_INFINITY, f64::max).floor().min(DEPTH_SIDE as f64 - 1.0);
                if first <= last { (first as usize, last as usize + 1) } else { (0, 0) }
            });
            for row in range[1].0..range[1].1 {
                for column in range[0].0..range[0].1 {
                    let centre = [low[0] + (column as f64 + 0.5) * picture.step[0], low[1] + (row as f64 + 0.5) * picture.step[1]];
                    if let Some(share) = weights(corners, centre) {
                        let at = row * DEPTH_SIDE + column;
                        picture.depth[at] = picture.depth[at].min(depth_at(corners, share, orthographic));
                    }
                }
            }
        }
        picture
    }

    fn nearest(&self, point: [f64; 2]) -> f64 {
        let [column, row]: [usize; 2] = std::array::from_fn(|axis| (((point[axis] - self.low[axis]) / self.step[axis]).max(0.0) as usize).min(DEPTH_SIDE - 1));
        self.depth[row * DEPTH_SIDE + column]
    }
}

/// 👆️ Whether the gesture never left the click's reach.
pub fn is_click(stroke: &FaceStroke<'_>) -> bool {
    let reach = CLICK_PIXELS * stroke.units_per_pixel;
    stroke.points.first().is_some_and(|&start| stroke.points.iter().all(|&point| dot(sub(point, start), sub(point, start)) <= reach * reach))
}

/// 🩹️ The ascending connected patch around `seed`: the faces reached over shared corner positions that face like it and
/// whose centre lies within `radius` of its centre.
pub fn patch(positions: &[[f64; 3]], indices: &[u32], seed: u32, radius: f64) -> Vec<u32> {
    let faces = indices.as_chunks::<3>().0;
    let Some(first) = faces.get(seed as usize) else { return Vec::new() };
    let corner = |at: u32| positions[at as usize];
    let normal = |face: &[u32; 3]| unit(cross(sub(corner(face[1]), corner(face[0])), sub(corner(face[2]), corner(face[0]))), [0.0; 3]);
    let centre = |face: &[u32; 3]| -> [f64; 3] { std::array::from_fn(|axis| face.iter().map(|&at| corner(at)[axis]).sum::<f64>() / 3.0) };
    let key = |at: u32| corner(at).map(|value| (value + 0.0).to_bits());
    let mut around: HashMap<[u64; 3], Vec<u32>> = HashMap::new();
    for (face, corners) in faces.iter().enumerate() {
        for &at in corners {
            around.entry(key(at)).or_default().push(face as u32);
        }
    }
    let (facing, middle) = (normal(first), centre(first));
    let mut taken = vec![false; faces.len()];
    taken[seed as usize] = true;
    let mut found = vec![seed];
    let mut next = 0;
    while let Some(&face) = found.get(next) {
        next += 1;
        for &at in &faces[face as usize] {
            for &neighbour in around.get(&key(at)).into_iter().flatten() {
                if std::mem::replace(&mut taken[neighbour as usize], true) {
                    continue;
                }
                let triangle = &faces[neighbour as usize];
                let away = sub(centre(triangle), middle);
                if dot(normal(triangle), facing) >= PATCH_FACING && dot(away, away) <= radius * radius {
                    found.push(neighbour);
                }
            }
        }
    }
    found.sort_unstable();
    found
}

/// 🎯️ The ascending faces of the world-space mesh a gesture covers. A rectangle or lasso takes the faces whose centre it
/// encloses, only those the camera sees unless `through`; a click takes the frontmost face under the pointer.
pub fn covered(camera: &FaceCamera, positions: &[[f64; 3]], indices: &[u32], stroke: &FaceStroke<'_>, through: bool) -> Vec<u32> {
    let axes = camera.screen_axes();
    let Some(drawn) = stroke.points.iter().map(|&point| camera.project(axes, point).map(|[x, y, _]| [x, y])).collect::<Option<Vec<_>>>() else { return Vec::new() };
    let screen: Vec<Option<[f64; 3]>> = positions.iter().map(|&point| camera.project(axes, point)).collect();
    let faces = indices.as_chunks::<3>().0;
    let corners = |face: &[u32; 3]| Some([screen[face[0] as usize]?, screen[face[1] as usize]?, screen[face[2] as usize]?]);
    if drawn.is_empty() {
        return Vec::new();
    }
    if is_click(stroke) {
        let hit = faces
            .iter()
            .enumerate()
            .filter_map(|(face, triangle)| {
                let corners = corners(triangle)?;
                Some((depth_at(corners, weights(corners, drawn[0])?, camera.orthographic), face as u32))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        return hit.map(|(_, face)| vec![face]).unwrap_or_default();
    }
    let polygon = if stroke.lasso {
        drawn
    } else {
        let (a, b) = (drawn[0], drawn[drawn.len() - 1]);
        vec![a, [b[0], a[1]], b, [a[0], b[1]]]
    };
    if polygon.len() < 3 {
        return Vec::new();
    }
    let low: [f64; 2] = std::array::from_fn(|axis| polygon.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min));
    let high: [f64; 2] = std::array::from_fn(|axis| polygon.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max));
    let enclosed: Vec<(u32, [f64; 3])> = faces
        .iter()
        .enumerate()
        .filter_map(|(face, triangle)| {
            let centre = std::array::from_fn(|axis| triangle.iter().map(|&corner| positions[corner as usize][axis]).sum::<f64>() / 3.0);
            let [x, y, depth] = camera.project(axes, centre)?;
            (x >= low[0] && x <= high[0] && y >= low[1] && y <= high[1] && inside(&polygon, [x, y])).then_some((face as u32, [x, y, depth]))
        })
        .collect();
    if through {
        return enclosed.into_iter().map(|(face, _)| face).collect();
    }
    let extent: [f64; 3] = std::array::from_fn(|axis| {
        let (low, high) = positions.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), point| (low.min(point[axis]), high.max(point[axis])));
        high - low
    });
    let slack = DEPTH_SLACK * dot(extent, extent).sqrt();
    let picture = DepthPicture::new(low, high, faces.iter().filter_map(corners), camera.orthographic);
    enclosed.into_iter().filter(|&(_, [x, y, depth])| depth <= picture.nearest([x, y]) + slack).map(|(face, _)| face).collect()
}

/// 📍️ One number per distinct corner position of the packed `positions`.
fn welded(positions: &[f32]) -> Vec<u32> {
    let mut points: HashMap<[u32; 3], u32> = HashMap::new();
    positions
        .as_chunks::<3>()
        .0
        .iter()
        .map(|position| {
            let next = points.len() as u32;
            *points.entry(position.map(|value| (value + 0.0).to_bits())).or_insert(next)
        })
        .collect()
}

/// 🌱️ The faces outside `selected` that share a corner position with it: one ring, or everything reachable when
/// `connected`. Ascending.
fn reached(positions: &[f32], indices: &[u32], selected: &[u32], connected: bool) -> Vec<u32> {
    let point = welded(positions);
    let faces = indices.as_chunks::<3>().0;
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); point.len()];
    for (face, corners) in faces.iter().enumerate() {
        for &corner in corners {
            around[point[corner as usize] as usize].push(face as u32);
        }
    }
    let mut taken = vec![false; faces.len()];
    let mut frontier: Vec<u32> = selected.iter().copied().filter(|&face| (face as usize) < faces.len()).collect();
    for &face in &frontier {
        taken[face as usize] = true;
    }
    let mut spent = vec![false; point.len()];
    let mut added = Vec::new();
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &face in &frontier {
            for &corner in &faces[face as usize] {
                let at = point[corner as usize] as usize;
                if std::mem::replace(&mut spent[at], true) {
                    continue;
                }
                for &neighbour in &around[at] {
                    if !std::mem::replace(&mut taken[neighbour as usize], true) {
                        next.push(neighbour);
                    }
                }
            }
        }
        added.extend_from_slice(&next);
        frontier = if connected { next } else { Vec::new() };
    }
    added.sort_unstable();
    added
}

/// ➕️ The faces one step of growing adds to `selected`.
pub fn grown(positions: &[f32], indices: &[u32], selected: &[u32]) -> Vec<u32> {
    reached(positions, indices, selected, false)
}

/// 🔗️ The faces that complete the connected parts `selected` touches.
pub fn connected(positions: &[f32], indices: &[u32], selected: &[u32]) -> Vec<u32> {
    reached(positions, indices, selected, true)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
