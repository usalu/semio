//! 🧵️ Funded custody and sizing for ordered native preview mesh parts.

use crate::MeshData;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

const MAX_PARTS: usize = 256;

/// 📏️ Upper bounds for concatenated preview channels before duplicate edge suppression.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewPartCounts {
    pub positions: usize,
    pub normals: usize,
    pub indices: usize,
    pub vertex_ids: usize,
    pub face_ids: usize,
    pub edge_positions: usize,
    pub edge_ids: usize,
}
semio_framework_value::artifact_retire_leaf!(PreviewPartCounts);

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "invalid preview part or revision") }
fn limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "preview part count or channel extent exceeded") }

impl PreviewPartCounts {
    fn of(part: &MeshData) -> Result<Self, ValueError> {
        let n = part.positions.len();
        if n % 3 != 0 || part.normals.len() != n || part.vertex_ids.len() != n / 3
            || part.indices.len() % 3 != 0 || part.face_ids.len() != part.indices.len() / 3
            || part.edge_positions.len() % 6 != 0 || part.edge_ids.len() != part.edge_positions.len() / 6
            || !part.colors.is_empty() || !part.uvs.is_empty() || !part.edge_vertex_ids.is_empty()
            || !part.edge_uvs.is_empty() || !part.edge_is_seam.is_empty() || part.paint_texture_base64.is_some()
            || !part.attributes.is_empty() || !part.materials.is_empty() || !part.textures.is_empty() {
            return Err(invalid());
        }
        Ok(Self { positions: n, normals: n, indices: part.indices.len(), vertex_ids: part.vertex_ids.len(),
            face_ids: part.face_ids.len(), edge_positions: part.edge_positions.len(), edge_ids: part.edge_ids.len() })
    }

    fn checked_add(self, other: Self) -> Result<Self, ValueError> {
        let add = |a: usize, b: usize| a.checked_add(b).ok_or_else(limit);
        let result = Self { positions: add(self.positions, other.positions)?, normals: add(self.normals, other.normals)?,
            indices: add(self.indices, other.indices)?, vertex_ids: add(self.vertex_ids, other.vertex_ids)?,
            face_ids: add(self.face_ids, other.face_ids)?, edge_positions: add(self.edge_positions, other.edge_positions)?,
            edge_ids: add(self.edge_ids, other.edge_ids)? };
        if result.positions / 3 > u32::MAX as usize { return Err(limit()); }
        Ok(result)
    }
}

/// 📦️ Retains ordered, independently allocated parts at stable addresses until funded retirement.
pub struct PreviewPartStage {
    revision: u64,
    parts: [Option<Box<MeshData>>; MAX_PARTS],
    length: usize,
    counts: PreviewPartCounts,
}
semio_framework_value::artifact_retire_struct!(PreviewPartStage { revision, parts, length, counts });

impl PreviewPartStage {
    /// 🌱️ Binds staging to the source revision without allocating.
    pub fn new(revision: u64) -> Self {
        Self { revision, parts: std::array::from_fn(|_| None), length: 0, counts: PreviewPartCounts::default() }
    }

    /// 📏️ Quotes the fixed work to transfer an already funded part into custody.
    pub fn admission_demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Box<MeshData>>() + std::mem::size_of::<PreviewPartCounts>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Transfers a valid part under a grant, returning it unchanged on refusal or insufficient grant.
    pub fn admit(&mut self, part: Box<MeshData>, revision: u64, grant: RetainedCloneGrant)
        -> Result<(Option<Box<MeshData>>, RetainedCloneProgress), (ValueError, Box<MeshData>)> {
        if revision != self.revision { return Err((invalid(), part)); }
        if self.length == MAX_PARTS { return Err((limit(), part)); }
        let demand = self.admission_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok((Some(part), Default::default())); }
        let counts = match PreviewPartCounts::of(&part).and_then(|next| self.counts.checked_add(next)) {
            Ok(counts) => counts,
            Err(error) => return Err((error, part)),
        };
        self.parts[self.length] = Some(part);
        self.length += 1;
        self.counts = counts;
        Ok((None, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🪪️ Returns the source revision bound to these parts.
    pub fn revision(&self) -> u64 { self.revision }
    /// 🔢️ Counts accepted parts in producer order.
    pub fn len(&self) -> usize { self.length }
    /// 📭️ Reports whether no parts have been admitted.
    pub fn is_empty(&self) -> bool { self.length == 0 }
    /// 📏️ Returns checked channel lengths before duplicate edge suppression.
    pub fn counts(&self) -> PreviewPartCounts { self.counts }
    /// 🧷️ Borrows a part at its stable address for remapping and flattening.
    pub fn part(&self, index: usize) -> Option<&MeshData> { self.parts.get(index)?.as_deref() }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
