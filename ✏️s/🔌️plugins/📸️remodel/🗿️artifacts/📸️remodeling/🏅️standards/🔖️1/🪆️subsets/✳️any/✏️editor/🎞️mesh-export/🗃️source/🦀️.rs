//! 🗃️ Incrementally indexes original bounded Remodel mesh leaves for borrowed GLB reads.
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{Placement, mesh_leaf_full_units, mesh_leaf_scalar, mesh_leaf_units, remodeling_durable_chunk, MESH_LEAF_PACKED, RemodelingDurableArtifact, RemodelingDurableArtifactStore, RemodelingMeshChild};
use semio_framework_mesh_engine::io::binary::stream::GlbSource;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::{cmp::Ordering, mem::size_of};

const MAX_VERTICES: usize = 1 << 20;
const MAX_TRIANGLES: usize = 1 << 20;
const MAX_BYTES: usize = 64 << 20;
const MAX_TEXTURE_BYTES: usize = 32 << 20;
const BOX_ID: &str = "remodeling-mesh-constant-box";
const CONTENT_PREFIX: &[u8] = b"remodeling-mesh-content:";

/// 🧊️ Whether an id names the constant empty or box mesh, with the work spent comparing.
pub fn constant_mesh(id: &str) -> (bool, bool, u64) {
    fn equal(actual: &[u8], expected: &[u8], work: &mut u64) -> bool {
        *work += 1;
        if actual.len() != expected.len() { return false; }
        for (left, right) in actual.iter().zip(expected) { *work += 1; if left != right { return false; } }
        true
    }
    let mut work = 0;
    let empty = equal(id.as_bytes(), b"remodeling-mesh-constant-empty", &mut work);
    let boxed = equal(id.as_bytes(), BOX_ID.as_bytes(), &mut work);
    (empty, boxed, work)
}

/// 🔎️ One ordered-map comparison at a time over the retained snapshot's original child identifier.
pub struct OriginalMeshLookup {
    store: usize,
    handle: usize,
    low: usize,
    high: usize,
    offset: usize,
    found: Option<usize>,
}
impl OriginalMeshLookup {
    pub fn new(store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild) -> Self {
        Self { store: std::ptr::from_ref(store).addr(), handle: std::ptr::from_ref(handle).addr(), low: 0, high: store.len(), offset: 0, found: None }
    }

    fn validate_source(&self, store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild) -> Result<(), ValueError> {
        if self.store == std::ptr::from_ref(store).addr() && self.handle == std::ptr::from_ref(handle).addr() {
            Ok(())
        } else {
            Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "mesh lookup source changed"))
        }
    }

    pub fn advance(&mut self, store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome {
        let mut work = 0;
        let result = (|| {
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < Self::DEMAND.copy_bytes || grant.maximum_depth < Self::DEMAND.depth || fuel < 1 {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            work = 1;
            self.validate_source(store, handle)?;
            if self.is_complete() {
                return Ok(RetainedCloneStep::Complete(Default::default()));
            }
            let index = self.low + (self.high - self.low) / 2;
            let (candidate, _) = store.get_index(index).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "mesh lookup could not read its ordered index"))?;
            let query = handle.child_id.as_bytes();
            let candidate = candidate.as_bytes();
            let order = match (query.get(self.offset), candidate.get(self.offset)) {
                (Some(query), Some(candidate)) if query == candidate => {
                    self.offset += 1;
                    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() }));
                }
                (Some(query), Some(candidate)) => query.cmp(candidate),
                _ => query.len().cmp(&candidate.len()),
            };
            self.offset = 0;
            match order {
                Ordering::Less => self.high = index,
                Ordering::Greater => self.low = index + 1,
                Ordering::Equal => self.found = Some(index),
            }
            let bytes = if order == Ordering::Equal { size_of::<Option<usize>>() } else { size_of::<usize>() };
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes + size_of::<usize>(), ..Default::default() };
            Ok(if self.is_complete() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })();
        RetainedWorkOutcome { result, work }
    }

    pub const DEMAND: RetirementDemand = RetirementDemand { copy_bytes: size_of::<Option<usize>>() + size_of::<usize>(), depth: 1, capacity_bytes: 0, release_bytes: 0 };

    pub fn is_complete(&self) -> bool { self.low == self.high || self.found.is_some() }

    pub fn result<'a>(&self, store: &'a RemodelingDurableArtifactStore, handle: &RemodelingMeshChild) -> Result<Option<&'a RemodelingDurableArtifact>, ValueError> {
        self.validate_source(store, handle)?;
        Ok(self.found.and_then(|index| store.get_index(index)).map(|(_, value)| value))
    }
}

/// ⚠️ A refusal and the original work already performed by the turn.
#[derive(Debug)]
pub struct SourceFailure { pub reason: &'static str, pub work: u64 }

/// 🧾️ One paid handle parsing turn.
pub struct HandleTurn { pub value: Option<u64>, pub complete: bool, pub copied_bytes: usize, pub work: u64 }

/// 🔢️ Incrementally parses the existing content-count spelling without bounding its text length.
pub struct HandleCountCursor { identity: Option<usize>, at: usize, value: u64, digits: usize, complete: bool }
impl HandleCountCursor {
    pub fn new() -> Self { Self { identity: None, at: 0, value: 0, digits: 0, complete: false } }
    pub fn advance(&mut self, handle: &RemodelingMeshChild, items: usize, copy_bytes: usize, depth: usize, fuel: u64) -> Result<HandleTurn, SourceFailure> {
        if items == 0 || copy_bytes < 64 || depth == 0 || fuel == 0 { return Ok(HandleTurn { value: self.complete.then_some(self.value), complete: self.complete, copied_bytes: 0, work: 0 }); }
        let identity = handle as *const RemodelingMeshChild as usize;
        if self.identity.is_some_and(|original| original != identity) { return Err(SourceFailure { reason: "mesh handle source changed", work: 1 }); }
        if self.complete { return Ok(HandleTurn { value: Some(self.value), complete: true, copied_bytes: 0, work: 1 }); }
        let text = handle.target.artifact_id.as_bytes();
        if self.at == text.len() {
            if self.at < CONTENT_PREFIX.len() || self.digits == 0 { return Err(SourceFailure { reason: "invalid mesh content count", work: 1 }); }
            self.complete = true;
            return Ok(HandleTurn { value: Some(self.value), complete: true, copied_bytes: 1, work: 1 });
        }
        let byte = text[self.at];
        let mut next = self.value;
        let mut digit = false;
        if self.at < CONTENT_PREFIX.len() {
            if byte != CONTENT_PREFIX[self.at] { return Err(SourceFailure { reason: "invalid mesh content prefix", work: 1 }); }
        } else if self.at == CONTENT_PREFIX.len() && byte == b'+' {
        } else if byte.is_ascii_digit() {
            next = self.value.checked_mul(10).and_then(|value| value.checked_add(u64::from(byte - b'0'))).ok_or(SourceFailure { reason: "mesh content count overflow", work: 1 })?;
            digit = true;
        } else { return Err(SourceFailure { reason: "invalid mesh content count", work: 1 }); }
        let mut copied = size_of::<usize>();
        if self.identity.is_none() { self.identity = Some(identity); copied += size_of::<Option<usize>>(); }
        if digit { self.value = next; self.digits += 1; copied += size_of::<u64>() + size_of::<usize>(); }
        self.at += 1;
        Ok(HandleTurn { value: None, complete: false, copied_bytes: copied, work: 1 })
    }
}

/// 🧾️ One funded source-index turn.
pub struct IndexTurn { pub complete: bool, pub copied_bytes: usize, pub retained_capacity_bytes: usize, pub work: u64 }

/// ♻️ One paid index retirement turn.
pub struct IndexCloseTurn { pub complete: bool, pub copied_bytes: usize, pub released_bytes: usize, pub work: u64 }

/// 🧭️ Stores only where each field and the texture begin; the original snapshot remains the sole owner of the bytes.
pub struct MeshIndex {
    first: [usize; 12], counts: [usize; 12], tags: [u8; 12], leaf: usize, total: usize, previous: Option<u8>, full: bool,
    texture_leaf: usize, texture_stride: usize, texture_len: usize, texture_identity: Option<usize>, texture_ready: bool,
    empty_mesh: bool, ready: bool, handle_identity: Option<usize>, artifact_identity: Option<usize>, closing: bool,
}

impl MeshIndex {
    /// 🌱️ Constructs an empty index without reading mesh content.
    pub fn new() -> Self { Self { first: [0; 12], counts: [0; 12], tags: [0; 12], leaf: 0, total: 0, previous: None, full: true, texture_leaf: 0, texture_stride: 0, texture_len: 0, texture_identity: None, texture_ready: false, empty_mesh: false, ready: false, handle_identity: None, artifact_identity: None, closing: false } }

    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn is_ready(&self) -> bool { self.ready && !self.closing }
    pub fn terminal_is_empty(&self) -> bool { true }
    pub fn next_release_demand(&self) -> usize { 0 }
    pub fn close_step(&mut self, _: usize, _: usize, _: usize, _: usize, _: u64) -> Result<IndexCloseTurn, SourceFailure> {
        if !self.closing { return Err(SourceFailure { reason: "mesh index is not closing", work: 0 }); }
        Ok(IndexCloseTurn { complete: true, copied_bytes: 0, released_bytes: 0, work: 0 })
    }

    /// 📏️ The index allocates nothing.
    pub fn next_capacity_demand(&self) -> usize { 0 }

    /// 🖼️ Whether a colour texture still has to be indexed before the source can be read.
    pub fn texture_pending(&self) -> bool { !self.texture_ready }

    /// ⏭️ Inspects one texture leaf per turn; an absent texture completes at once.
    pub fn advance_texture(&mut self, texture: Option<&RemodelingDurableArtifact>, items: usize, copy_bytes: usize, depth: usize, fuel: u64) -> Result<IndexTurn, SourceFailure> {
        if items == 0 || copy_bytes < 128 || depth == 0 || fuel < 4 { return Ok(IndexTurn { complete: self.texture_ready, copied_bytes: 0, retained_capacity_bytes: 0, work: 0 }); }
        if self.closing { return Err(SourceFailure { reason: "mesh index is closing", work: 1 }); }
        let done = |complete| Ok(IndexTurn { complete, copied_bytes: 4 * size_of::<usize>(), retained_capacity_bytes: 0, work: 2 });
        let Some(artifact) = texture.filter(|_| self.counts[4] != 0 && !self.empty_mesh) else { self.texture_ready = true; return done(true) };
        let identity = artifact as *const RemodelingDurableArtifact as usize;
        if self.texture_identity.is_some_and(|original| original != identity) { return Err(SourceFailure { reason: "mesh texture source changed", work: 1 }); }
        self.texture_identity = Some(identity);
        if self.texture_leaf == artifact.chunks.len() { self.texture_ready = true; return done(true); }
        let chunk = remodeling_durable_chunk(&artifact.chunks[self.texture_leaf]).filter(|chunk| !chunk.is_empty()).ok_or(SourceFailure { reason: "mesh texture leaf exceeds bound", work: 2 })?;
        if self.texture_leaf == 0 { self.texture_stride = chunk.len(); }
        if chunk.len() > self.texture_stride || self.texture_len != self.texture_leaf * self.texture_stride { return Err(SourceFailure { reason: "non-canonical mesh texture framing", work: 2 }); }
        self.texture_len = self.texture_len.checked_add(chunk.len()).filter(|total| *total <= MAX_TEXTURE_BYTES).ok_or(SourceFailure { reason: "mesh texture exceeds bound", work: 2 })?;
        self.texture_leaf += 1;
        done(false)
    }

    fn finish(&mut self) -> Result<(), &'static str> {
        let c = &self.counts; let vertices = c[0] / 3; let triangles = c[3] / 3;
        if c[0] == 0 || c[0] % 3 != 0 || c[3] == 0 || c[3] % 3 != 0 || vertices > MAX_VERTICES || triangles > MAX_TRIANGLES || !(c[1] == 0 || c[1] == c[0]) || !(c[2] == 0 || c[2] == vertices * 3 || c[2] == vertices * 4) || !(c[4] == 0 || c[4] == vertices * 2) || !(c[5] == 0 || c[5] == triangles) || !(c[6] == 0 || c[6] == vertices) || c[7] > MAX_TRIANGLES * 6 || c[8] > MAX_TRIANGLES * 3 || c[9] > MAX_TRIANGLES * 4 || c[10] > MAX_TRIANGLES * 3 || c[11] > 24_576 { return Err("invalid bounded mesh envelope"); }
        self.ready = true; Ok(())
    }

    /// ⏭️ Inspects one leaf header per turn.
    pub fn advance(&mut self, handle: &RemodelingMeshChild, declared: u64, original: Option<&RemodelingDurableArtifact>, items: usize, copy_bytes: usize, capacity_bytes: usize, depth: usize, fuel: u64) -> Result<IndexTurn, SourceFailure> {
        if items == 0 || copy_bytes < 128 || capacity_bytes < self.next_capacity_demand() || depth == 0 || fuel < 80 { return Ok(IndexTurn { complete: self.ready, copied_bytes: 0, retained_capacity_bytes: 0, work: 0 }); }
        if self.closing { return Err(SourceFailure { reason: "mesh index is closing", work: 1 }); }
        let mut work = 1;
        let handle_identity = handle as *const RemodelingMeshChild as usize;
        if self.handle_identity.is_some_and(|identity| identity != handle_identity) { return Err(SourceFailure { reason: "mesh handle source changed", work }); }
        if self.ready {
            if !self.empty_mesh && !original.is_some_and(|artifact| self.artifact_identity == Some(artifact as *const RemodelingDurableArtifact as usize)) { return Err(SourceFailure { reason: "mesh artifact source changed", work }); }
            return Ok(IndexTurn { complete: true, copied_bytes: 0, retained_capacity_bytes: 0, work });
        }
        let (empty, placeholder, compared) = constant_mesh(&handle.child_id); work += compared;
        if empty || placeholder { self.handle_identity = Some(handle_identity); self.empty_mesh = true; self.ready = true; return Ok(IndexTurn { complete: true, copied_bytes: 2 + size_of::<Option<usize>>(), retained_capacity_bytes: 0, work }); }
        work += 1;
        let artifact = original.filter(|value| value.kind == "mesh").ok_or(SourceFailure { reason: "mesh content is absent", work })?;
        work += 1;
        if declared != artifact.chunks.len() as u64 || declared == 0 { return Err(SourceFailure { reason: "mesh leaf count differs", work }); }
        let artifact_identity = artifact as *const RemodelingDurableArtifact as usize;
        if self.artifact_identity.is_some_and(|identity| identity != artifact_identity) { return Err(SourceFailure { reason: "mesh artifact source changed", work }); }
        let binding = usize::from(self.handle_identity.is_none()) * size_of::<Option<usize>>() + usize::from(self.artifact_identity.is_none()) * size_of::<Option<usize>>();
        work += 1;
        if self.leaf == artifact.chunks.len() { self.finish().map_err(|reason| SourceFailure { reason, work })?; return Ok(IndexTurn { complete: true, copied_bytes: binding + 1, retained_capacity_bytes: 0, work }); }
        let chunk = remodeling_durable_chunk(&artifact.chunks[self.leaf]).ok_or(SourceFailure { reason: "mesh leaf exceeds bound", work })?;
        work += 1;
        let &tag = chunk.first().ok_or(SourceFailure { reason: "empty mesh leaf", work })?;
        let field = tag & !MESH_LEAF_PACKED;
        if field > 11 || self.previous.is_some_and(|last| field < last) { return Err(SourceFailure { reason: "invalid mesh field order", work }); }
        let total = self.total.checked_add(chunk.len()).filter(|total| *total <= MAX_BYTES).ok_or(SourceFailure { reason: "mesh content exceeds bound", work })?;
        let scalar = field < 10;
        let units = mesh_leaf_units(chunk).ok_or(SourceFailure { reason: "invalid mesh scalar length", work })?;
        if scalar && self.previous == Some(field) && (!self.full || self.tags[field as usize] != tag) { return Err(SourceFailure { reason: "non-canonical mesh leaf framing", work }); }
        let count = self.counts[field as usize].checked_add(units).ok_or(SourceFailure { reason: "mesh field count overflow", work })?;
        if self.handle_identity.is_none() { self.handle_identity = Some(handle_identity); }
        if self.artifact_identity.is_none() { self.artifact_identity = Some(artifact_identity); }
        if self.previous != Some(field) { self.first[field as usize] = self.leaf; }
        self.counts[field as usize] = count; self.tags[field as usize] = tag; self.total = total; self.previous = Some(field); self.full = mesh_leaf_full_units(tag) == Some(units); self.leaf += 1;
        Ok(IndexTurn { complete: false, copied_bytes: binding + 5 * size_of::<usize>() + size_of::<Option<u8>>(), retained_capacity_bytes: 0, work })
    }

    /// 🔎️ Borrows the exact immutable artifacts supplied by the original metered lookup.
    pub fn source<'a>(&'a self, original: Option<&'a RemodelingDurableArtifact>, texture: Option<&'a RemodelingDurableArtifact>) -> MeshSource<'a> { MeshSource { index: self, original, texture, placement: Placement::default() } }
}

/// 🧊️ Read-only scalar projection over an indexed immutable snapshot.
pub struct MeshSource<'a> { index: &'a MeshIndex, original: Option<&'a RemodelingDurableArtifact>, texture: Option<&'a RemodelingDurableArtifact>, placement: Placement }

impl MeshSource<'_> {
    /// 📍️ Reads positions and normals where `placement` puts them.
    pub fn placed(mut self, placement: &Placement) -> Self {
        self.placement = placement.clone();
        self
    }

    fn scalar(&self, tag: usize, at: usize, work: &mut u64) -> Option<u32> {
        *work += 1;
        if at >= self.index.counts[tag] { return None; }
        let per_leaf = mesh_leaf_full_units(self.index.tags[tag])?;
        let leaf = remodeling_durable_chunk(self.original?.chunks.get(self.index.first[tag] + at / per_leaf)?)?;
        mesh_leaf_scalar(&leaf, at % per_leaf)
    }
    fn vector<const N: usize>(&self, tag: usize, vertex: usize, work: &mut u64) -> Option<[f32; N]> {
        let start = vertex.checked_mul(N)?;
        let mut value = [0.0; N];
        for (axis, part) in value.iter_mut().enumerate() { *part = f32::from_bits(self.scalar(tag, start.checked_add(axis)?, work)?); }
        Some(value)
    }

    /// 🎨️ Whether every vertex carries a colour.
    pub fn has_colors(&self) -> bool { self.index.counts[2] != 0 }

    /// 🖌️ The colour of one vertex as bytes, without any alpha the content carries.
    pub fn color(&self, vertex: usize) -> (Option<[u8; 3]>, u64) {
        let stride = self.index.counts[2] / (self.index.counts[0] / 3).max(1);
        let mut work = 0;
        let mut color = [0; 3];
        for (axis, part) in color.iter_mut().enumerate() {
            let Some(bits) = self.scalar(2, vertex * stride + axis, &mut work) else { return (None, work) };
            *part = (f32::from_bits(bits).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        (Some(color), work)
    }
}

impl GlbSource for MeshSource<'_> {
    fn read_work(&self) -> u64 { 5 }
    fn valid_layout(&self) -> bool {
        !self.index.closing && self.index.ready
            && (self.index.empty_mesh || self.original.is_some_and(|artifact| self.index.artifact_identity == Some(artifact as *const RemodelingDurableArtifact as usize)))
            && (self.index.texture_len == 0 || self.texture.is_some_and(|artifact| self.index.texture_identity == Some(artifact as *const RemodelingDurableArtifact as usize)))
    }
    fn vertices(&self) -> usize { self.index.counts[0] / 3 }
    fn indices(&self) -> usize { self.index.counts[3] }
    fn has_normals(&self) -> bool { self.index.counts[1] == self.index.counts[0] }
    fn has_uvs(&self) -> bool { self.index.counts[4] != 0 }
    fn uv(&self, vertex: usize) -> (Option<[f32; 2]>, u64) { let mut work = 0; let value = self.vector(4, vertex, &mut work); (value, work) }
    fn position(&self, vertex: usize) -> (Option<[f32; 3]>, u64) { let mut work = 0; let value = self.vector(0, vertex, &mut work).map(|point: [f32; 3]| self.placement.world(point.map(f64::from)).map(|value| value as f32)); (value, work) }
    fn normal(&self, vertex: usize) -> (Option<[f32; 3]>, u64) { let mut work = 0; let turn = Placement { rotation_wxyz: self.placement.rotation_wxyz, ..Placement::default() }; let value = self.vector(1, vertex, &mut work).map(|normal: [f32; 3]| turn.world(normal.map(f64::from)).map(|value| value as f32)); (value, work) }
    fn index(&self, index: usize) -> (Option<u32>, u64) { let mut work = 0; let value = self.scalar(3, index, &mut work); (value, work) }
    fn texture_len(&self) -> usize { self.index.texture_len }
    fn texture_run(&self, at: usize) -> Option<&[u8]> {
        if at >= self.index.texture_len { return None; }
        remodeling_durable_chunk(self.texture?.chunks.get(at / self.index.texture_stride)?)?.get(at % self.index.texture_stride..)
    }
    fn texture_byte(&self, at: usize) -> (Option<u8>, u64) {
        let value = (at < self.index.texture_len).then(|| remodeling_durable_chunk(self.texture?.chunks.get(at / self.index.texture_stride)?)?.get(at % self.index.texture_stride).copied()).flatten();
        (value, 1)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
