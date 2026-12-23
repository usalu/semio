//! 🧱️ One batch of instances of one mesh: packed transforms, colors, highlight flags and ids, every instance addressed by its index in the batch.

use super::*;
use ui_scene::math::Vec3;

/// 📦️ The most instances one batch holds.
pub const WORLD_BATCH_INSTANCE_CAPACITY: usize = 262_144;

/// ✅️ The instance is selected.
pub const WORLD_BATCH_SELECTED: u8 = 1;

/// 🖱️ The pointer is over the instance.
pub const WORLD_BATCH_HOVERED: u8 = 2;

/// 🚰️ Records one run holds at most, so that one upload stays small.
pub const WORLD_BATCH_RUN_CAPACITY: u32 = 4_096;

/// 🧵️ The record runs to upload again for `changed` (ascending instance indices) of a batch of `count`: neighbours at most one unchanged record apart share a run of at most [`WORLD_BATCH_RUN_CAPACITY`].
/// 📎️ <https://github.com/mrdoob/three.js/blob/r182/src/renderers/webgl/WebGLAttributes.js> merges update ranges by the same rule and is the oracle.
pub fn world_instance_batch_runs(changed: &[u32], count: u32) -> Vec<std::ops::Range<u32>> {
    let mut runs: Vec<std::ops::Range<u32>> = Vec::new();
    for &index in changed.iter().filter(|&&index| index < count) {
        match runs.last_mut() {
            Some(last) if index <= last.end + 1 && index < last.start + WORLD_BATCH_RUN_CAPACITY => last.end = last.end.max(index + 1),
            _ => runs.push(index..index + 1),
        }
    }
    runs
}

/// 🚨️ Why an instance was not admitted into a batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldBatchFault {
    Capacity,
    IdCapacity,
}

/// 🧱️ Instances of one mesh in struct-of-arrays form: 40 bytes of transform, 4 of color, 1 of flags and the id text per instance.
#[derive(Clone, Debug, Default)]
pub struct WorldInstanceBatch {
    pub mesh_key: String,
    id_text: String,
    id_ends: Vec<u32>,
    transforms: Vec<[f32; 10]>,
    colors: Vec<[u8; 4]>,
    flags: Vec<u8>,
}

impl WorldInstanceBatch {
    pub fn new(mesh_key: &str) -> Self {
        Self { mesh_key: mesh_key.to_string(), ..Self::default() }
    }

    pub fn len(&self) -> usize {
        self.transforms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transforms.is_empty()
    }

    /// ➕️ Appends one instance and returns its index.
    pub fn push(&mut self, id: &str, position: [f32; 3], rotation: [f32; 4], scale: [f32; 3], color: [u8; 4]) -> Result<u32, WorldBatchFault> {
        if self.len() == WORLD_BATCH_INSTANCE_CAPACITY {
            return Err(WorldBatchFault::Capacity);
        }
        if id.len() > WORLD_INTERACTION_ID_BYTE_CAPACITY {
            return Err(WorldBatchFault::IdCapacity);
        }
        let index = self.len() as u32;
        self.id_text.push_str(id);
        self.id_ends.push(self.id_text.len() as u32);
        self.transforms.push([position[0], position[1], position[2], rotation[0], rotation[1], rotation[2], rotation[3], scale[0], scale[1], scale[2]]);
        self.colors.push(color);
        self.flags.push(0);
        Ok(index)
    }

    pub fn id(&self, index: u32) -> Option<&str> {
        let index = index as usize;
        let end = *self.id_ends.get(index)? as usize;
        let start = index.checked_sub(1).map_or(0, |previous| self.id_ends[previous] as usize);
        self.id_text.get(start..end)
    }

    /// 📐️ Translation times rotation times scale, as the single-instance path composes it.
    pub fn model(&self, index: u32) -> Option<Mat4> {
        let [px, py, pz, qx, qy, qz, qw, sx, sy, sz] = *self.transforms.get(index as usize)?;
        Some(Mat4::translation(Vec3::new(px, py, pz)).mul(Mat4::from_quat(qx, qy, qz, qw).mul(Mat4::scale_vec(Vec3::new(sx, sy, sz)))))
    }

    pub fn color(&self, index: u32) -> Option<[u8; 4]> {
        self.colors.get(index as usize).copied()
    }

    pub fn flags(&self) -> &[u8] {
        &self.flags
    }

    /// 🎯️ The nearest instance whose mesh box the ray hits, with the ray parameter of the hit; the ray is taken into each instance's own frame.
    pub fn pick(&self, origin: Vec3, direction: Vec3, min: [f32; 3], max: [f32; 3]) -> Option<(u32, f32)> {
        let mut nearest: Option<(u32, f32)> = None;
        for index in 0..self.len() as u32 {
            let inverse = self.model(index)?.inverse();
            let local = inverse.transform_point(origin);
            let along = inverse.transform_point(origin.add(direction)).sub(local);
            if let Some(distance) = ray_aabb_slab(local, along, min, max) {
                if nearest.is_none_or(|(_, held)| distance < held) {
                    nearest = Some((index, distance));
                }
            }
        }
        nearest
    }

    /// 🔲️ The instances whose projected mesh centre lies in the rectangle `[x0, y0, x1, y1]` of a viewport `[x, y, width, height]`.
    pub fn marquee(&self, view_projection: Mat4, centre: [f32; 3], viewport: [f32; 4], rectangle: [f32; 4]) -> Vec<u32> {
        let columns = view_projection.cols;
        (0..self.len() as u32)
            .filter(|index| {
                let Some(model) = self.model(*index) else { return false };
                let point = model.transform_point(Vec3::new(centre[0], centre[1], centre[2]));
                let world = [point.x, point.y, point.z];
                let clip = |row: usize| columns[0][row] * world[0] + columns[1][row] * world[1] + columns[2][row] * world[2] + columns[3][row];
                let w = clip(3);
                if w <= 0.0 {
                    return false;
                }
                let x = viewport[0] + (clip(0) / w + 1.0) * 0.5 * viewport[2];
                let y = viewport[1] + (1.0 - clip(1) / w) * 0.5 * viewport[3];
                x >= rectangle[0] && x <= rectangle[2] && y >= rectangle[1] && y <= rectangle[3]
            })
            .collect()
    }

    /// 🖍️ Sets `flag` on exactly the instances named in `ids` and returns the indices whose flags changed.
    pub fn mark(&mut self, flag: u8, ids: &std::collections::HashSet<&str>) -> Vec<u32> {
        let mut changed = Vec::new();
        let mut start = 0;
        for (index, end) in self.id_ends.iter().enumerate() {
            let id = &self.id_text[start..*end as usize];
            start = *end as usize;
            let next = if ids.contains(id) { self.flags[index] | flag } else { self.flags[index] & !flag };
            if next != self.flags[index] {
                self.flags[index] = next;
                changed.push(index as u32);
            }
        }
        changed
    }
}
