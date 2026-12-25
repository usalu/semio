//! 🧊️ The volume projection both editor windows draw: one instance per visible cell, whose mesh tells the cell's state by shape and size, so no state depends on colour alone and the inside of the grid stays visible.

use super::{cell_extent, cell_origin, float_color, instance_record, linear_color, mesh_entry, tile_mesh, TILE_MESH_PREFIX};
use crate::schema::snapshot::{cell_key, Grid3dSnapshot};
use semio_framework_value::DslValue;
use std::collections::{BTreeMap, BTreeSet};

/// 🥞️ One shown layer per axis, `0` meaning all of them and `n` the layer `n - 1`, plus whether hidden cells stay as ghosts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layers {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub ghost: bool,
}

impl Layers {
    /// 👁️ Whether a cell is shown, so it can be picked and acted on.
    pub fn shows(&self, (x, y, z): (u32, u32, u32)) -> bool {
        [(self.x, x), (self.y, y), (self.z, z)].into_iter().all(|(layer, at)| layer == 0 || layer - 1 == at)
    }
}

/// 🚦️ What one cell is, in the document or in the running collapse. Tile states name the tile's index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    Masked,
    Contradiction,
    Pinned(usize),
    Decided(usize),
    Restricted(u32),
    Open(u32),
}

/// 🌊️ Where the search is: cell indices in `z`, `y`, `x` order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub active: Option<usize>,
    pub wave: BTreeSet<usize>,
    pub contradiction: Option<usize>,
    pub retracted: Option<usize>,
    pub undone: BTreeSet<usize>,
}

/// 🧊️ One projected scene and the `z` layer it was cut to, if the shown volume was too large to draw.
pub struct Volume {
    pub meshes: DslValue,
    pub instances: DslValue,
}

/// 🔢️ The linear index of a cell.
pub fn cell_index(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> usize {
    (z as usize * snapshot.height as usize + y as usize) * snapshot.width as usize + x as usize
}

/// 🔢️ The cell of a linear index.
pub fn cell_at(snapshot: &Grid3dSnapshot, index: usize) -> (u32, u32, u32) {
    let (width, height) = (snapshot.width.max(1) as usize, snapshot.height.max(1) as usize);
    ((index % width) as u32, (index / width % height) as u32, (index / (width * height)) as u32)
}

/// 📄️ The states the document alone gives its cells: masked, pinned, restricted or open over every tile.
pub fn document_states(snapshot: &Grid3dSnapshot) -> Vec<CellState> {
    let total = snapshot.width as usize * snapshot.height as usize * snapshot.depth as usize;
    let tiles = snapshot.tiles.len() as u32;
    let index_of: BTreeMap<&str, usize> = snapshot.tiles.iter().enumerate().map(|(index, tile)| (tile.id.as_str(), index)).collect();
    let mut states = vec![CellState::Open(tiles); total];
    let inside = |x: u32, y: u32, z: u32| (x < snapshot.width && y < snapshot.height && z < snapshot.depth).then(|| cell_index(snapshot, x, y, z));
    for cell in &snapshot.restricted {
        if let Some(at) = inside(cell.x, cell.y, cell.z) {
            states[at] = CellState::Restricted(cell.tile_ids.iter().filter(|id| index_of.contains_key(id.as_str())).count() as u32);
        }
    }
    for cell in &snapshot.pinned {
        if let (Some(at), Some(&tile)) = (inside(cell.x, cell.y, cell.z), index_of.get(cell.tile_id.as_str())) {
            states[at] = CellState::Pinned(tile);
        }
    }
    for cell in &snapshot.masked {
        if let Some(at) = inside(cell.x, cell.y, cell.z) {
            states[at] = CellState::Masked;
        }
    }
    states
}

type Corner = [f32; 3];

const NEUTRAL: [f32; 4] = [0.55, 0.6, 0.68, 1.0];
const ACCENT: [f32; 4] = [0.95, 0.66, 0.15, 1.0];
const ALARM: [f32; 4] = [0.86, 0.2, 0.2, 1.0];

fn triangle(mesh: &mut semio_framework::MeshData, corners: [Corner; 3], color: [f32; 4]) {
    let [a, b, c] = corners;
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt().max(f32::EPSILON);
    let start = (mesh.positions.len() / 3) as u32;
    for corner in corners {
        mesh.positions.extend_from_slice(&corner);
        mesh.normals.extend_from_slice(&[normal[0] / length, normal[1] / length, normal[2] / length]);
        mesh.colors.extend_from_slice(&linear_color(color));
    }
    mesh.indices.extend_from_slice(&[start, start + 1, start + 2]);
}

fn block(mesh: &mut semio_framework::MeshData, min: Corner, max: Corner, color: [f32; 4]) {
    let corner = |i: usize| [if i & 1 == 0 { min[0] } else { max[0] }, if i & 2 == 0 { min[1] } else { max[1] }, if i & 4 == 0 { min[2] } else { max[2] }];
    for [a, b, c, d] in [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]] {
        triangle(mesh, [corner(a), corner(b), corner(c)], color);
        triangle(mesh, [corner(a), corner(c), corner(d)], color);
    }
}

fn cube(mesh: &mut semio_framework::MeshData, center: Corner, side: f32, color: [f32; 4]) {
    let half = side * 0.5;
    block(mesh, center.map(|value| value - half), center.map(|value| value + half), color);
}

fn cage(mesh: &mut semio_framework::MeshData, thickness: f32, color: [f32; 4]) {
    let (low, high) = (0.04, 0.96);
    for axis in 0..3 {
        for first in [low, high - thickness] {
            for second in [low, high - thickness] {
                let (mut min, mut max) = ([first; 3], [first + thickness; 3]);
                min[axis] = low;
                max[axis] = high;
                min[(axis + 2) % 3] = second;
                max[(axis + 2) % 3] = second + thickness;
                block(mesh, min, max, color);
            }
        }
    }
}

fn pyramid_mark(mesh: &mut semio_framework::MeshData, color: [f32; 4]) {
    let (a, b, c, d) = ([0.62, 0.62, 0.98], [0.98, 0.62, 0.98], [0.8, 0.98, 0.98], [0.8, 0.74, 0.66]);
    for face in [[a, b, c], [a, d, b], [b, d, c], [c, d, a]] {
        triangle(mesh, face, color);
    }
}

fn open_side(count: u32, tiles: u32) -> f32 {
    0.12 + 0.5 * (count.max(1) as f32 / tiles.max(1) as f32).min(1.0)
}

fn tile_body(snapshot: &Grid3dSnapshot, tile: usize) -> semio_framework::MeshData {
    let mut mesh = snapshot.tiles.get(tile).map(tile_mesh).unwrap_or_default();
    for value in &mut mesh.positions {
        *value = 0.09 + *value * 0.82;
    }
    mesh.edge_positions.iter_mut().for_each(|value| *value = 0.09 + *value * 0.82);
    mesh
}

fn state_mesh(snapshot: &Grid3dSnapshot, state: CellState, active: bool, wave: bool, undone: bool) -> semio_framework::MeshData {
    let tiles = snapshot.tiles.len() as u32;
    let mut mesh = match state {
        CellState::Decided(tile) | CellState::Pinned(tile) => tile_body(snapshot, tile),
        _ => semio_framework::MeshData::default(),
    };
    match state {
        CellState::Masked => block(&mut mesh, [0.3, 0.3, 0.02], [0.7, 0.7, 0.06], [0.2, 0.21, 0.25, 1.0]),
        CellState::Contradiction => {
            for axis in 0..3 {
                let (mut min, mut max) = ([0.44; 3], [0.56; 3]);
                min[axis] = 0.08;
                max[axis] = 0.92;
                block(&mut mesh, min, max, ALARM);
            }
            cage(&mut mesh, 0.05, ALARM);
        }
        CellState::Pinned(_) => cage(&mut mesh, 0.035, ACCENT),
        CellState::Decided(_) => {}
        CellState::Restricted(count) => {
            cage(&mut mesh, 0.018, NEUTRAL);
            cube(&mut mesh, [0.5; 3], open_side(count, tiles), float_color(None, ACCENT));
            for corner in [[0.1, 0.1, 0.1], [0.9, 0.1, 0.1], [0.1, 0.9, 0.1], [0.9, 0.9, 0.1]] {
                cube(&mut mesh, corner, 0.09, ACCENT);
            }
        }
        CellState::Open(count) => {
            cage(&mut mesh, 0.018, NEUTRAL);
            cube(&mut mesh, [0.5; 3], open_side(count, tiles), NEUTRAL);
        }
    }
    if active {
        cage(&mut mesh, 0.09, ACCENT);
    }
    if wave {
        for axis in 0..3 {
            for side in [0.06, 0.94] {
                let mut center = [0.5; 3];
                center[axis] = side;
                cube(&mut mesh, center, 0.1, ACCENT);
            }
        }
    }
    if undone {
        pyramid_mark(&mut mesh, ALARM);
    }
    mesh
}

fn mesh_id(snapshot: &Grid3dSnapshot, state: CellState) -> String {
    let tile = |index: usize| snapshot.tiles.get(index).map_or("", |tile| tile.id.as_str());
    match state {
        CellState::Masked => "masked".to_string(),
        CellState::Contradiction => "contradiction".to_string(),
        CellState::Pinned(index) => format!("pin:{}", tile(index)),
        CellState::Decided(index) => format!("{TILE_MESH_PREFIX}{}", tile(index)),
        CellState::Restricted(count) => format!("restricted:{count}"),
        CellState::Open(count) => format!("open:{count}"),
    }
}

fn label(snapshot: &Grid3dSnapshot, key: &str, state: CellState) -> String {
    let tile = |index: usize| snapshot.tiles.get(index).map_or("", |tile| tile.label.as_deref().unwrap_or(&tile.id));
    match state {
        CellState::Masked => format!("{key} ⨯"),
        CellState::Contradiction => format!("{key} ∅"),
        CellState::Pinned(index) => format!("{key} 📌 {}", tile(index)),
        CellState::Decided(index) => format!("{key} = {}", tile(index)),
        CellState::Restricted(count) => format!("{key} ⊆ {count}"),
        CellState::Open(count) => format!("{key} ? {count}"),
    }
}

/// 🧊️ Projects the states of every cell through the shown layers. Hidden cells are dropped, or kept as faint unpickable corner ghosts.
pub fn volume(snapshot: &Grid3dSnapshot, states: &[CellState], layers: Layers, marks: &Marks) -> Volume {
    let shown = |index: &usize| layers.shows(cell_at(snapshot, *index));
    let visible: Vec<usize> = (0..states.len()).filter(shown).collect();
    let mut meshes: BTreeMap<String, semio_framework::MeshData> = BTreeMap::new();
    let mut instances = Vec::with_capacity(visible.len());
    let mut record = |index: usize, key: String, mesh: String, text: String, ghost: bool| {
        let (x, y, z) = cell_at(snapshot, index);
        let mut value = instance_record(key, mesh, cell_origin(snapshot, x, y, z), cell_extent(snapshot, x, y, z), text);
        if let (true, DslValue::Object(fields)) = (ghost, &mut value) {
            fields.push(("disabled".to_string(), DslValue::Bool(true)));
        }
        instances.push(value);
    };
    for &index in &visible {
        let (x, y, z) = cell_at(snapshot, index);
        let key = cell_key(x, y, z);
        let state = if marks.contradiction == Some(index) { CellState::Contradiction } else { states[index] };
        let (active, wave, undone) = (marks.active == Some(index), marks.wave.contains(&index), marks.undone.contains(&index));
        let mut id = mesh_id(snapshot, state);
        for (set, suffix) in [(active, "|active"), (wave, "|wave"), (undone, "|undone")] {
            if set {
                id.push_str(suffix);
            }
        }
        meshes.entry(id.clone()).or_insert_with(|| state_mesh(snapshot, state, active, wave, undone));
        let text = label(snapshot, &key, state);
        record(index, key, id, text, false);
    }
    if layers.ghost {
        for index in (0..states.len()).filter(|index| !shown(index)) {
            let (x, y, z) = cell_at(snapshot, index);
            let key = cell_key(x, y, z);
            meshes.entry("ghost".to_string()).or_insert_with(|| {
                let mut mesh = semio_framework::MeshData::default();
                cube(&mut mesh, [0.5; 3], 0.08, NEUTRAL);
                mesh
            });
            record(index, key.clone(), "ghost".to_string(), key, true);
        }
    }
    Volume { meshes: DslValue::Array(meshes.into_iter().map(|(id, data)| mesh_entry(id, data)).collect()), instances: DslValue::Array(instances) }
}
