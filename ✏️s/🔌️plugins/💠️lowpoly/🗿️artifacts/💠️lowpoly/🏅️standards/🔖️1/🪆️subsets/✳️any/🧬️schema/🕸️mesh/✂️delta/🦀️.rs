//! ✂️ The sparse change of a managed mesh: the runs of vertices, half-edges and faces that differ, the new list lengths
//! and the channels that changed. An edit of a large mesh travels and undoes as this delta instead of the whole mesh.
//! See [`LowpolyMeshState`].

use super::{LowpolyMeshAttribute, LowpolyMeshFace, LowpolyMeshHalfedge, LowpolyMeshMaterial, LowpolyMeshState, LowpolyMeshTexture, LowpolyMeshVertex};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📏️ Pessimistic wire cost of one vertex, half-edge and face.
const VERTEX_BYTES: usize = 112;
const HALFEDGE_BYTES: usize = 112;
const FACE_BYTES: usize = 56;

macro_rules! mesh_run {
    ($(#[$meta:meta])* $run:ident, $element:ty) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
        #[canonical_json(owner = semio_framework_pack_json)]
        pub struct $run {
            pub start: u32,
            pub values: Vec<$element>,
        }
    };
}
mesh_run!(
    /// 📍️ Consecutive changed or appended vertices.
    LowpolyMeshVertexRun, LowpolyMeshVertex);
mesh_run!(
    /// 🔗️ Consecutive changed or appended half-edges.
    LowpolyMeshHalfedgeRun, LowpolyMeshHalfedge);
mesh_run!(
    /// 🔷️ Consecutive changed or appended faces.
    LowpolyMeshFaceRun, LowpolyMeshFace);

/// ✂️ One sparse mesh change; runs ascend, a `…_count` shortens or confirms its list after the runs, `None` leaves it.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyMeshDelta {
    pub vertices: Vec<LowpolyMeshVertexRun>,
    pub vertex_count: Option<u32>,
    pub halfedges: Vec<LowpolyMeshHalfedgeRun>,
    pub halfedge_count: Option<u32>,
    pub faces: Vec<LowpolyMeshFaceRun>,
    pub face_count: Option<u32>,
    pub uv_seams: Option<Vec<u32>>,
    pub attributes: Vec<LowpolyMeshAttribute>,
    pub removed_attributes: Vec<String>,
    pub materials: Option<Vec<LowpolyMeshMaterial>>,
    pub textures: Option<Vec<LowpolyMeshTexture>>,
}

fn changed_runs<T: Clone + PartialEq>(before: &[T], after: &[T]) -> Vec<(u32, Vec<T>)> {
    let mut runs: Vec<(u32, Vec<T>)> = Vec::new();
    for (index, value) in after.iter().enumerate() {
        if before.get(index) == Some(value) {
            continue;
        }
        match runs.last_mut() {
            Some((start, values)) if *start as usize + values.len() == index => values.push(value.clone()),
            _ => runs.push((index as u32, vec![value.clone()])),
        }
    }
    runs
}

fn lay_runs<'a, T: Clone + 'a>(list: &mut Vec<T>, runs: impl Iterator<Item = (u32, &'a [T])>, count: Option<u32>) -> Result<(), ValueError> {
    let refuse = |cause: &str| ValueError::new(ValueRefusalKind::InvalidValue, format!("mesh delta {cause}"));
    for (start, values) in runs {
        let start = start as usize;
        if start > list.len() {
            return Err(refuse("leaves a gap"));
        }
        let held = values.len().min(list.len() - start);
        list[start..start + held].clone_from_slice(&values[..held]);
        list.extend_from_slice(&values[held..]);
    }
    if let Some(count) = count {
        if count as usize > list.len() {
            return Err(refuse("ends past its values"));
        }
        list.truncate(count as usize);
    }
    Ok(())
}

impl LowpolyMeshDelta {
    /// 🧮️ The change that turns `before` into `after`.
    pub fn between(before: &LowpolyMeshState, after: &LowpolyMeshState) -> Self {
        let count = |held: usize, next: usize| (held != next).then_some(next as u32);
        Self {
            vertices: changed_runs(&before.vertices, &after.vertices).into_iter().map(|(start, values)| LowpolyMeshVertexRun { start, values }).collect(),
            vertex_count: count(before.vertices.len(), after.vertices.len()),
            halfedges: changed_runs(&before.halfedges, &after.halfedges).into_iter().map(|(start, values)| LowpolyMeshHalfedgeRun { start, values }).collect(),
            halfedge_count: count(before.halfedges.len(), after.halfedges.len()),
            faces: changed_runs(&before.faces, &after.faces).into_iter().map(|(start, values)| LowpolyMeshFaceRun { start, values }).collect(),
            face_count: count(before.faces.len(), after.faces.len()),
            uv_seams: (before.uv_seams != after.uv_seams).then(|| after.uv_seams.clone()),
            attributes: after.attributes.iter().filter(|channel| !before.attributes.contains(channel)).cloned().collect(),
            removed_attributes: before.attributes.iter().filter(|held| after.attributes.iter().all(|channel| channel.name != held.name)).map(|held| held.name.clone()).collect(),
            materials: (before.materials != after.materials).then(|| after.materials.clone()),
            textures: (before.textures != after.textures).then(|| after.textures.clone()),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// ▶️ Writes the change onto `state`; a run that leaves a gap or a length past the written values is refused.
    pub fn apply(&self, state: &mut LowpolyMeshState) -> Result<(), ValueError> {
        lay_runs(&mut state.vertices, self.vertices.iter().map(|run| (run.start, run.values.as_slice())), self.vertex_count)?;
        lay_runs(&mut state.halfedges, self.halfedges.iter().map(|run| (run.start, run.values.as_slice())), self.halfedge_count)?;
        lay_runs(&mut state.faces, self.faces.iter().map(|run| (run.start, run.values.as_slice())), self.face_count)?;
        if let Some(seams) = &self.uv_seams {
            state.uv_seams.clone_from(seams);
        }
        state.attributes.retain(|held| !self.removed_attributes.contains(&held.name));
        for channel in &self.attributes {
            match state.attributes.iter_mut().find(|held| held.name == channel.name) {
                Some(held) => *held = channel.clone(),
                None => state.attributes.push(channel.clone()),
            }
        }
        state.attributes.sort_by(|left, right| left.name.cmp(&right.name));
        if let Some(materials) = &self.materials {
            state.materials.clone_from(materials);
        }
        if let Some(textures) = &self.textures {
            state.textures.clone_from(textures);
        }
        Ok(())
    }

    /// 📏️ A pessimistic estimate of the bytes this change occupies in one operation.
    pub fn estimated_bytes(&self) -> usize {
        let channels: usize = self.attributes.iter().map(|channel| 128 + channel.values.len() * 48 + channel.indices.as_ref().map_or(0, |indices| indices.len() * 8)).sum();
        let textures: usize = self.textures.iter().flatten().map(|texture| 128 + texture.bytes.len() * 2).sum();
        self.vertices.iter().map(|run| 32 + run.values.len() * VERTEX_BYTES).sum::<usize>()
            + self.halfedges.iter().map(|run| 32 + run.values.len() * HALFEDGE_BYTES).sum::<usize>()
            + self.faces.iter().map(|run| 32 + run.values.len() * FACE_BYTES).sum::<usize>()
            + self.uv_seams.as_ref().map_or(0, |seams| seams.len() * 8)
            + self.materials.as_ref().map_or(0, |materials| materials.len() * 512)
            + channels
            + textures
    }

    /// ✂️ The same change as a sequence of deltas of at most `budget` estimated bytes each, applied in order; the lengths
    /// and channels travel with the last. A single channel larger than `budget` stays whole.
    pub fn split(self, budget: usize) -> Vec<Self> {
        if self.estimated_bytes() <= budget {
            return vec![self];
        }
        let Self { vertices, vertex_count, halfedges, halfedge_count, faces, face_count, uv_seams, attributes, removed_attributes, materials, textures } = self;
        let mut parts = Vec::new();
        for run in vertices {
            for (piece, values) in run.values.chunks((budget / VERTEX_BYTES).max(1)).enumerate() {
                let start = run.start + (piece * (budget / VERTEX_BYTES).max(1)) as u32;
                parts.push(Self { vertices: vec![LowpolyMeshVertexRun { start, values: values.to_vec() }], ..Self::default() });
            }
        }
        for run in halfedges {
            for (piece, values) in run.values.chunks((budget / HALFEDGE_BYTES).max(1)).enumerate() {
                let start = run.start + (piece * (budget / HALFEDGE_BYTES).max(1)) as u32;
                parts.push(Self { halfedges: vec![LowpolyMeshHalfedgeRun { start, values: values.to_vec() }], ..Self::default() });
            }
        }
        for run in faces {
            for (piece, values) in run.values.chunks((budget / FACE_BYTES).max(1)).enumerate() {
                let start = run.start + (piece * (budget / FACE_BYTES).max(1)) as u32;
                parts.push(Self { faces: vec![LowpolyMeshFaceRun { start, values: values.to_vec() }], ..Self::default() });
            }
        }
        let mut joined: Vec<Self> = Vec::new();
        for part in parts {
            match joined.last_mut().filter(|held| held.estimated_bytes() + part.estimated_bytes() <= budget) {
                Some(held) => {
                    held.vertices.extend(part.vertices);
                    held.halfedges.extend(part.halfedges);
                    held.faces.extend(part.faces);
                }
                None => joined.push(part),
            }
        }
        let tail = Self { vertex_count, halfedge_count, face_count, uv_seams, attributes, removed_attributes, materials, textures, ..Self::default() };
        if !tail.is_empty() {
            joined.push(tail);
        }
        joined
    }
}

impl LowpolyMeshState {
    /// 📏️ A pessimistic estimate of the bytes the topology of this mesh occupies in one operation.
    pub fn estimated_bytes(&self) -> usize {
        self.vertices.len() * VERTEX_BYTES + self.halfedges.len() * HALFEDGE_BYTES + self.faces.len() * FACE_BYTES
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
