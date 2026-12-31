//! 🕸️ Mesh handles of the remodeling snapshot: the mesh child handle, the chunk assembly, the content handles, the resolution envelope and the bounded mesh chunks with the test mesh workspace. See [`super`].

use super::asset_handles_and_durable_content::{
    remodeling_durable_chunk, RemodelingDurableArtifactStore, RemodelingMeshChild, REMODELING_BOUNDED_MESH_TRIANGLES, REMODELING_BOUNDED_MESH_VERTICES, REMODELING_BOX_MESH_CHILD_ID, REMODELING_EMPTY_MESH_CHILD_ID, REMODELING_MESH_CONTENT_BYTES,
};
#[cfg(any(test, feature = "testkit"))]
use super::asset_handles_and_durable_content::{RemodelingContentDigest, RemodelingContentKind};
use super::buffers::ByteBuffer;
use super::asset_handles_and_durable_content::remodeling_asset;
use super::RemodelingSnapshot;
use semio_framework::MeshData;
#[cfg(any(test, feature = "testkit"))]
use std::collections::BTreeMap;
use std::sync::Arc;

//#region 🧩️Composition
//#region 🔖️MeshHandle
fn mesh_child_handle(child_id: String, artifact_id: String) -> RemodelingMeshChild {
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "mesh".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id, dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}

#[cfg(any(test, feature = "testkit"))]
fn mesh_digest_bytes(chunks: impl IntoIterator<Item = impl AsRef<[u8]>>) -> String {
    let mut digest = RemodelingContentDigest::default();
    for chunk in chunks {
        digest.record(chunk.as_ref());
    }
    digest.content_id(RemodelingContentKind::Mesh)
}

/// 🗜️ Tag bit of a quantised leaf; the low bits are the field. Positions (0) are `u16` steps inside the box of the
/// mesh that every such leaf repeats (`min`, `step`, three `f32` each), normals (1) are octahedral `i8` pairs, indices
/// (3) are `i16` offsets from the leaf's `u32` base, texture coordinates (4) are `u16` shares of `0..=1`. Other leaves
/// hold `f32` or `u32` scalars, edge seams and texture text hold bytes.
/// <https://jcgt.org/published/0003/02/01/>
pub const MESH_LEAF_PACKED: u8 = 0x80;
const POSITION_HEADER: usize = 24;
const PACKED_VERTICES_PER_LEAF: usize = 678;
const PACKED_NORMALS_PER_LEAF: usize = 2_047;
const PACKED_INDICES_PER_LEAF: usize = 2_045;
const PACKED_UVS_PER_LEAF: usize = 1_023;
const MESH_FIELD_LIMITS: [usize; 12] = [
    REMODELING_BOUNDED_MESH_VERTICES * 3,
    REMODELING_BOUNDED_MESH_VERTICES * 3,
    REMODELING_BOUNDED_MESH_VERTICES * 4,
    REMODELING_BOUNDED_MESH_TRIANGLES * 3,
    REMODELING_BOUNDED_MESH_VERTICES * 2,
    REMODELING_BOUNDED_MESH_TRIANGLES,
    REMODELING_BOUNDED_MESH_VERTICES,
    REMODELING_BOUNDED_MESH_TRIANGLES * 6,
    REMODELING_BOUNDED_MESH_TRIANGLES * 3,
    REMODELING_BOUNDED_MESH_TRIANGLES * 4,
    REMODELING_BOUNDED_MESH_TRIANGLES * 3,
    24_576,
];

/// 📏️ Scalars every leaf of `tag` but the last of its field holds; `None` for a field of bytes.
pub fn mesh_leaf_full_units(tag: u8) -> Option<usize> {
    match tag {
        0x80 => Some(PACKED_VERTICES_PER_LEAF * 3),
        0x81 => Some(PACKED_NORMALS_PER_LEAF * 3),
        0x83 => Some(PACKED_INDICES_PER_LEAF),
        0x84 => Some(PACKED_UVS_PER_LEAF * 2),
        0..=9 => Some(1_023),
        _ => None,
    }
}

/// 🔢️ Scalars (bytes for seams and texture text) of one leaf; `None` when its tag or length is malformed.
pub fn mesh_leaf_units(leaf: &[u8]) -> Option<usize> {
    let (&tag, values) = leaf.split_first()?;
    let records = |header: usize, width: usize| values.len().checked_sub(header).filter(|rest| rest % width == 0).map(|rest| rest / width);
    match tag {
        0x80 => records(POSITION_HEADER, 6).map(|vertices| vertices * 3),
        0x81 => records(0, 2).map(|normals| normals * 3),
        0x83 => records(4, 2),
        0x84 => records(0, 4).map(|coordinates| coordinates * 2),
        0..=9 => records(0, 4),
        10 | 11 => Some(values.len()),
        _ => None,
    }
}

/// 🔎️ Scalar `slot` of a numeric leaf as the bits of its `f32` or `u32`.
pub fn mesh_leaf_scalar(leaf: &[u8], slot: usize) -> Option<u32> {
    let (&tag, values) = leaf.split_first()?;
    let half = |at: usize| Some(u16::from_le_bytes(values.get(at..at + 2)?.try_into().ok()?));
    let word = |at: usize| Some(u32::from_le_bytes(values.get(at..at + 4)?.try_into().ok()?));
    Some(match tag {
        0x80 => (f32::from_bits(word(slot % 3 * 4)?) + f32::from(half(POSITION_HEADER + slot * 2)?) * f32::from_bits(word(12 + slot % 3 * 4)?)).to_bits(),
        0x81 => {
            let pair = values.get(slot / 3 * 2..slot / 3 * 2 + 2)?;
            octahedral_normal([pair[0] as i8, pair[1] as i8])[slot % 3].to_bits()
        }
        0x83 => word(0)?.wrapping_add_signed(i32::from(half(4 + slot * 2)? as i16)),
        0x84 => (f32::from(half(slot * 2)?) / 65_535.0).to_bits(),
        0..=9 => word(slot * 4)?,
        _ => return None,
    })
}

fn octahedral_normal(code: [i8; 2]) -> [f32; 3] {
    let [u, v] = code.map(|value| f32::from(value.max(-127)) / 127.0);
    let z = 1.0 - u.abs() - v.abs();
    let (x, y) = if z < 0.0 { ((1.0 - v.abs()).copysign(u), (1.0 - u.abs()).copysign(v)) } else { (u, v) };
    let length = (x * x + y * y + z * z).sqrt();
    [x / length, y / length, z / length]
}

fn octahedral_code(normal: &[f32]) -> [i8; 2] {
    let sum = normal[0].abs() + normal[1].abs() + normal[2].abs();
    if !(sum > 0.0 && sum.is_finite()) {
        return [0, 0];
    }
    let (mut u, mut v) = (normal[0] / sum, normal[1] / sum);
    if normal[2] < 0.0 {
        (u, v) = ((1.0 - v.abs()).copysign(u), (1.0 - u.abs()).copysign(v));
    }
    [u, v].map(|value| (value.clamp(-1.0, 1.0) * 127.0).round() as i8)
}

/// 🧳️ How the numeric fields of one reconstructed mesh are quantised: the box of its positions and the fields
/// (bit `n` for field `n`) whose values fit a packed leaf.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct MeshPacking {
    origin: [f32; 3],
    step: [f32; 3],
    fields: u16,
}

impl MeshPacking {
    pub fn of(mesh: &MeshData) -> Self {
        let mut low = [f32::INFINITY; 3];
        let mut high = [f32::NEG_INFINITY; 3];
        for position in mesh.positions.as_chunks::<3>().0 {
            for axis in 0..3 {
                low[axis] = low[axis].min(position[axis]);
                high[axis] = high[axis].max(position[axis]);
            }
        }
        let step: [f32; 3] = std::array::from_fn(|axis| (high[axis] - low[axis]) / 65_535.0);
        let boxed = !mesh.positions.is_empty() && mesh.positions.iter().all(|value| value.is_finite()) && step.iter().all(|value| value.is_finite());
        let near = |window: &[u32]| window.iter().max().zip(window.iter().min()).is_some_and(|(high, low)| high - low <= u32::from(u16::MAX));
        let fits = [
            (0, boxed),
            (1, mesh.normals.len() == mesh.positions.len()),
            (3, mesh.indices.chunks(PACKED_INDICES_PER_LEAF).all(near)),
            (4, mesh.uvs.iter().all(|value| (0.0..=1.0).contains(value))),
        ];
        Self { origin: if boxed { low } else { [0.0; 3] }, step: if boxed { step } else { [0.0; 3] }, fields: fits.iter().filter(|(_, fits)| *fits).fold(0, |set, (field, _)| set | 1 << field) }
    }

    /// 📦️ The packed leaf of `field` starting at scalar `at` with the scalars it took (none once the field is
    /// written); `None` for a field this mesh keeps unpacked.
    pub fn leaf(&self, mesh: &MeshData, field: u8, at: usize) -> Option<(Vec<u8>, usize)> {
        fn window<T>(values: &[T], at: usize, length: usize) -> &[T] {
            &values[at.min(values.len())..values.len().min(at + length)]
        }
        if field > 4 || self.fields & 1 << field == 0 {
            return None;
        }
        let mut leaf = vec![MESH_LEAF_PACKED | field];
        let used = match field {
            0 => {
                let values = window(&mesh.positions, at, PACKED_VERTICES_PER_LEAF * 3);
                leaf.extend(self.origin.iter().chain(&self.step).flat_map(|value| value.to_le_bytes()));
                for (slot, value) in values.iter().enumerate() {
                    let (origin, step) = (self.origin[slot % 3], self.step[slot % 3]);
                    let code = if step > 0.0 { ((value - origin) / step).round().clamp(0.0, 65_535.0) as u16 } else { 0 };
                    leaf.extend_from_slice(&code.to_le_bytes());
                }
                values.len()
            }
            1 => {
                let values = window(&mesh.normals, at, PACKED_NORMALS_PER_LEAF * 3);
                leaf.extend(values.as_chunks::<3>().0.iter().flat_map(|normal| octahedral_code(normal).map(|code| code as u8)));
                values.len()
            }
            3 => {
                let values = window(&mesh.indices, at, PACKED_INDICES_PER_LEAF);
                let base = values.iter().min().map_or(0, |low| low.saturating_add(32_768));
                leaf.extend_from_slice(&base.to_le_bytes());
                leaf.extend(values.iter().flat_map(|index| (index.wrapping_sub(base) as u16).to_le_bytes()));
                values.len()
            }
            _ => {
                let values = window(&mesh.uvs, at, PACKED_UVS_PER_LEAF * 2);
                leaf.extend(values.iter().flat_map(|value| ((value * 65_535.0).round() as u16).to_le_bytes()));
                values.len()
            }
        };
        Some((leaf, used))
    }
}

/// 🖼️ MIME type and pixel size of a PNG or JPEG, read from its leading bytes.
pub fn remodeling_texture_layout(bytes: &[u8]) -> Option<(&'static str, u32, u32)> {
    let short = |at: usize| Some(u32::from(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?)));
    let long = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(("image/png", long(16)?, long(20)?));
    }
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut at = 2;
    loop {
        let (&0xFF, &marker) = (bytes.get(at)?, bytes.get(at + 1)?) else { return None };
        if matches!(marker, 0xC0..=0xC2) {
            return Some(("image/jpeg", short(at + 7)?, short(at + 5)?));
        }
        at += 2 + short(at + 2)? as usize;
    }
}

/// 🧱️ Folds one field-tagged mesh leaf (`[tag, values…]`, fields in ascending order, see [`MESH_LEAF_PACKED`]) into `mesh`.
pub fn apply_mesh_chunk(mesh: &mut MeshData, last_field: Option<u8>, bytes: &[u8]) -> bool {
    let Some(&tag) = bytes.first() else { return false };
    let field = tag & !MESH_LEAF_PACKED;
    let Some(units) = mesh_leaf_units(bytes) else { return false };
    if field > 11 || last_field.is_some_and(|previous| field < previous) {
        return false;
    }
    let values = &bytes[1..];
    match field {
        0 | 1 | 2 | 4 | 7 | 9 => {
            let target = match field {
                0 => &mut mesh.positions,
                1 => &mut mesh.normals,
                2 => &mut mesh.colors,
                4 => &mut mesh.uvs,
                7 => &mut mesh.edge_positions,
                _ => &mut mesh.edge_uvs,
            };
            let limit = MESH_FIELD_LIMITS[usize::from(field)];
            if target.len().checked_add(units).is_none_or(|count| count > limit) {
                return false;
            }
            for slot in 0..units {
                let Some(bits) = mesh_leaf_scalar(bytes, slot) else { return false };
                target.push(f32::from_bits(bits));
            }
        }
        3 | 5 | 6 | 8 => {
            let target = match field {
                3 => &mut mesh.indices,
                5 => &mut mesh.face_ids,
                6 => &mut mesh.vertex_ids,
                _ => &mut mesh.edge_ids,
            };
            let limit = MESH_FIELD_LIMITS[usize::from(field)];
            if target.len().checked_add(units).is_none_or(|count| count > limit) {
                return false;
            }
            for slot in 0..units {
                let Some(value) = mesh_leaf_scalar(bytes, slot) else { return false };
                target.push(value);
            }
        }
        10 => {
            if mesh.edge_is_seam.len().checked_add(values.len()).is_none_or(|count| count > MESH_FIELD_LIMITS[10]) {
                return false;
            }
            mesh.edge_is_seam.extend_from_slice(values);
        }
        _ => {
            let Ok(value) = std::str::from_utf8(values) else { return false };
            if mesh.paint_texture_base64.as_ref().map_or(0, String::len).checked_add(value.len()).is_none_or(|count| count > MESH_FIELD_LIMITS[11]) {
                return false;
            }
            mesh.paint_texture_base64.get_or_insert_with(String::new).push_str(value);
        }
    }
    true
}

pub(super) fn mesh_from_durable_chunks(chunks: &[ByteBuffer]) -> Option<MeshData> {
    let mut mesh = MeshData::default();
    let mut last_field = None;
    let mut bytes = 0usize;
    for encoded in chunks {
        let chunk = remodeling_durable_chunk(encoded)?;
        bytes = bytes.checked_add(chunk.len()).filter(|total| *total <= REMODELING_MESH_CONTENT_BYTES)?;
        if !apply_mesh_chunk(&mut mesh, last_field, &chunk) {
            return None;
        }
        last_field = chunk.first().map(|tag| tag & !MESH_LEAF_PACKED);
    }
    mesh_is_within_resolution_envelope(&mesh).then_some(mesh)
}

/// 🔗️ The composed mesh child a durable reconstructed or imported mesh publishes.
pub fn remodeling_mesh_content_handle(content_id: &str, chunk_count: u64) -> RemodelingMeshChild {
    mesh_child_handle(content_id.into(), format!("remodeling-mesh-content:{chunk_count}"))
}

pub fn remodeling_mesh_content_handle_parts(handle: &RemodelingMeshChild) -> Option<(&str, u64)> {
    let chunk_count = handle.target.artifact_id.strip_prefix("remodeling-mesh-content:")?;
    Some((&handle.child_id, chunk_count.parse().ok()?))
}

/// 🧷️ Whether an ID is reserved for a built-in mesh instead of stored content.
pub fn is_reserved_remodeling_mesh_child_id(id: &str) -> bool {
    matches!(id, REMODELING_EMPTY_MESH_CHILD_ID | REMODELING_BOX_MESH_CHILD_ID)
}

/// 🧊️ Stable empty-mesh handle with no process-owned payload.
pub fn empty_remodeling_mesh_handle() -> RemodelingMeshChild {
    mesh_child_handle(REMODELING_EMPTY_MESH_CHILD_ID.into(), "remodeling-mesh-constant:empty".into())
}

/// 📦️ Stable bounded placeholder handle with no process-owned payload.
pub fn placeholder_remodeling_mesh_handle() -> RemodelingMeshChild {
    mesh_child_handle(REMODELING_BOX_MESH_CHILD_ID.into(), "remodeling-mesh-constant:box".into())
}

fn mesh_field_layout_is_valid(counts: &[usize; 12]) -> bool {
    let vertices = counts[0] / 3;
    let triangles = counts[3] / 3;
    counts[0].is_multiple_of(3)
        && counts[3].is_multiple_of(3)
        && counts.iter().zip(MESH_FIELD_LIMITS).all(|(&count, limit)| count <= limit)
        && (counts[1] == 0 || counts[1] == vertices * 3)
        && (counts[2] == 0 || counts[2] == vertices * 3 || counts[2] == vertices * 4)
        && (counts[4] == 0 || counts[4] == vertices * 2)
        && (counts[5] == 0 || counts[5] == triangles)
        && (counts[6] == 0 || counts[6] == vertices)
}

pub fn mesh_is_within_resolution_envelope(mesh: &MeshData) -> bool {
    let counts = [
        mesh.positions.len(), mesh.normals.len(), mesh.colors.len(), mesh.indices.len(),
        mesh.uvs.len(), mesh.face_ids.len(), mesh.vertex_ids.len(), mesh.edge_positions.len(),
        mesh.edge_ids.len(), mesh.edge_uvs.len(), mesh.edge_is_seam.len(),
        mesh.paint_texture_base64.as_ref().map_or(0, String::len),
    ];
    mesh_field_layout_is_valid(&counts)
        && mesh.indices.iter().all(|index| usize::try_from(*index).is_ok_and(|index| index < counts[0] / 3))
}

/// 🧮️ Accumulates the durable mesh envelope without constructing geometry.
#[derive(Clone, Copy, Default)]
pub(super) struct MeshDurableValidation {
    counts: [usize; 12],
    bytes: usize,
    last_field: Option<u8>,
    largest_index: Option<u32>,
}

impl MeshDurableValidation {
    /// 📏️ Checks one bounded original leaf and keeps just its envelope facts.
    pub(super) fn accept_leaf(&mut self, encoded: &ByteBuffer) -> Option<()> {
        let leaf = remodeling_durable_chunk(encoded)?;
        let units = mesh_leaf_units(leaf)?;
        let field = *leaf.first()? & !MESH_LEAF_PACKED;
        if self.last_field.is_some_and(|previous| field < previous) {
            return None;
        }
        let bytes = self.bytes.checked_add(leaf.len()).filter(|total| *total <= REMODELING_MESH_CONTENT_BYTES)?;
        let index = usize::from(field);
        let count = self.counts.get(index)?.checked_add(units).filter(|count| *count <= MESH_FIELD_LIMITS[index])?;
        let mut largest_index = self.largest_index;
        match field {
            3 => {
                for slot in 0..units {
                    largest_index = largest_index.max(Some(mesh_leaf_scalar(leaf, slot)?));
                }
            }
            11 => { std::str::from_utf8(&leaf[1..]).ok()?; }
            _ => {}
        }
        self.counts[index] = count;
        self.bytes = bytes;
        self.last_field = Some(field);
        self.largest_index = largest_index;
        Some(())
    }

    /// ✅️ Checks the complete field counts and the largest triangle index.
    pub(super) fn is_valid(&self) -> bool {
        mesh_field_layout_is_valid(&self.counts)
            && self.largest_index.is_none_or(|index| usize::try_from(index).is_ok_and(|index| index < self.counts[0] / 3))
    }
}

/// 🔍️ Checks durable mesh contents without allocating a render mesh.
pub(super) fn durable_mesh_is_valid(chunks: &[ByteBuffer]) -> bool {
    let mut validation = MeshDurableValidation::default();
    chunks.iter().all(|chunk| validation.accept_leaf(chunk).is_some()) && validation.is_valid()
}

/// 🧱️ Returns the durable raw chunk count without reconstructing or cloning mesh fields.
pub fn bounded_remodeling_mesh_chunk_count(store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild) -> Option<u64> {
    let (content_id, chunk_count) = remodeling_mesh_content_handle_parts(handle)?;
    let artifact = store.get(content_id).filter(|artifact| artifact.kind == "mesh")?;
    (u64::try_from(artifact.chunks.len()).ok() == Some(chunk_count)).then_some(chunk_count)
}

/// 🧱️ Resolves one admitted durable mesh chunk without cloning the reconstructed mesh.
pub fn bounded_remodeling_mesh_chunk(store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild, index: u64) -> Option<Arc<[u8]>> {
    let chunk_count = bounded_remodeling_mesh_chunk_count(store, handle)?;
    if index >= chunk_count {
        return None;
    }
    let artifact = store.get(&handle.child_id)?;
    Some(Arc::from(remodeling_durable_chunk(artifact.chunks.get(usize::try_from(index).ok()?)?)?))
}

/// 🧱️ Resolves only fixed constants or durable content admitted by the resolution envelope.
pub fn resolve_bounded_remodeling_mesh(store: &RemodelingDurableArtifactStore, handle: &RemodelingMeshChild) -> Option<MeshData> {
    match handle.child_id.as_str() {
        REMODELING_EMPTY_MESH_CHILD_ID => Some(MeshData::default()),
        REMODELING_BOX_MESH_CHILD_ID => Some(semio_framework::mesh_from_kind("box")),
        _ => {
            let chunk_count = bounded_remodeling_mesh_chunk_count(store, handle)?;
            let artifact = store.get(&handle.child_id)?;
            (u64::try_from(artifact.chunks.len()).ok() == Some(chunk_count)).then(|| mesh_from_durable_chunks(&artifact.chunks)).flatten()
        }
    }
}

/// 🗿️ The reconstructed or imported surface of `results.mesh` with its colour texture attached; `None` for the empty and placeholder handles, which are never a result.
pub fn resolve_remodeling_result_mesh(snapshot: &RemodelingSnapshot) -> Option<MeshData> {
    let result = &snapshot.results.mesh;
    remodeling_mesh_content_handle_parts(&result.mesh)?;
    let mut mesh = resolve_bounded_remodeling_mesh(&snapshot.durable_artifacts, &result.mesh)?;
    if mesh.indices.is_empty() {
        return None;
    }
    if let Some(asset_id) = result.texture_asset_id.as_deref().filter(|_| !mesh.uvs.is_empty()) {
        mesh.paint_texture_base64 = Some(remodeling_asset(snapshot, asset_id).filter(|asset| matches!(asset.mime.as_str(), "image/png" | "image/jpeg"))?.data);
    }
    Some(mesh)
}

#[cfg(any(test, feature = "testkit"))]
static REMODELING_TEST_MESHES: std::sync::OnceLock<std::sync::Mutex<BTreeMap<String, MeshData>>> = std::sync::OnceLock::new();

#[cfg(any(test, feature = "testkit"))]
fn remodeling_test_meshes() -> &'static std::sync::Mutex<BTreeMap<String, MeshData>> {
    REMODELING_TEST_MESHES.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

#[cfg(any(test, feature = "testkit"))]
pub fn mint_and_stash_mesh(mesh: MeshData) -> RemodelingMeshChild {
    let bytes = semio_framework_pack_json::to_json_string(&mesh).into_bytes();
    let child_id = mesh_digest_bytes([bytes.as_slice()]);
    remodeling_test_meshes().lock().expect("remodeling test mesh lock").insert(child_id.clone(), mesh);
    mesh_child_handle(child_id, "remodeling-mesh".into())
}

#[cfg(any(test, feature = "testkit"))]
pub fn remodeling_mesh_workspace(handle: &RemodelingMeshChild) -> Option<MeshData> {
    if handle.child_id == REMODELING_EMPTY_MESH_CHILD_ID {
        return Some(MeshData::default());
    }
    if handle.child_id == REMODELING_BOX_MESH_CHILD_ID {
        return Some(semio_framework::mesh_from_kind("box"));
    }
    remodeling_test_meshes().lock().expect("remodeling test mesh lock").get(&handle.child_id).cloned()
}
//#endregion 🔖️MeshHandle
//#endregion 🧩️Composition

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
