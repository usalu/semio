//! ☁️ Cropping the stored clouds to a box together with the mesh: every column that runs parallel to a cloud (positions,
//! colours, confidence, classification, sparse colours and point quality) is read leaf by leaf, filtered a slice at a time
//! and written back leaf by leaf, in the form it was stored in.

use super::{EDIT_SLICE, LEAVES_PER_OP};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::alignment::inside_box;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{decode_point_quality, point_quality_text, INSPECTION_MIME, POINT_QUALITY_ASSET_ID};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_durable_chunk, ByteBuffer, DenseCloud, Float32Buffer, RemodelingContentDigest, RemodelingContentKind, RemodelingSnapshot, SparseCloud, REMODELING_DURABLE_CHUNK_RAW_BYTES, DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME};
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::{self, AppendContent};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::ReconstructionAssetCommit;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use std::sync::Arc;

/// 🧾️ One stored column of a cloud, in the order they are rewritten: positions first, they decide which points stay.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    SparsePoints,
    SparseColours,
    ColourAsset,
    Quality,
    DensePoints,
    DenseColours,
    DenseColourAsset,
    DenseConfidence,
    DenseClasses,
}

const COLUMNS: [Column; 9] = [Column::SparsePoints, Column::SparseColours, Column::ColourAsset, Column::Quality, Column::DensePoints, Column::DenseColours, Column::DenseColourAsset, Column::DenseConfidence, Column::DenseClasses];

impl Column {
    /// 📏️ Bytes per point; the quality asset is one text.
    fn stride(self) -> usize {
        match self {
            Self::SparsePoints | Self::DensePoints => 12,
            Self::SparseColours | Self::ColourAsset | Self::DenseColours | Self::DenseColourAsset => 3,
            Self::DenseConfidence => 4,
            Self::Quality | Self::DenseClasses => 1,
        }
    }

    fn dense(self) -> bool {
        matches!(self, Self::DensePoints | Self::DenseColours | Self::DenseColourAsset | Self::DenseConfidence | Self::DenseClasses)
    }
}

/// 🗄️ How a column is stored.
#[derive(Clone, Copy)]
enum Form {
    Inline,
    Content(RemodelingContentKind, Option<&'static str>),
}

/// 💾️ A rewritten column.
enum Stored {
    Inline(Vec<u8>),
    Content(String, u64),
}

impl Stored {
    fn floats(self) -> Float32Buffer {
        match self {
            Self::Inline(bytes) => Float32Buffer::Inline { values: bytes.as_chunks::<4>().0.iter().map(|value| f32::from_le_bytes(*value)).collect() },
            Self::Content(content_id, chunk_count) => Float32Buffer::Content { content_id, chunk_count },
        }
    }

    fn bytes(self) -> Option<ByteBuffer> {
        match self {
            Self::Inline(bytes) => Some(ByteBuffer(bytes)),
            Self::Content(..) => None,
        }
    }
}

/// 🛠️ The column being rewritten: its leaves still to read, the bytes read, the bytes kept and the leaves written.
struct Work {
    column: Column,
    form: Form,
    content: Option<String>,
    leaf: usize,
    data: Vec<u8>,
    at: usize,
    out: Vec<u8>,
    written: usize,
    leaves: Vec<ByteBuffer>,
    digest: RemodelingContentDigest,
}

/// 📤️ What cropping the clouds changes: `None` leaves a cloud as it is, `Some(None)` removes it.
pub struct CroppedClouds {
    pub appends: Vec<RemodelingMutation>,
    pub sparse: Option<Option<SparseCloud>>,
    pub dense: Option<Option<DenseCloud>>,
    pub assets: Vec<ReconstructionAssetCommit>,
}

impl CroppedClouds {
    /// 🕳️ Whether both clouds keep every point.
    pub fn is_unchanged(&self) -> bool {
        self.sparse.is_none() && self.dense.is_none()
    }
}

/// ✂️ The resumable crop of both clouds.
pub struct CloudCrop {
    scene: Arc<RemodelingSnapshot>,
    center: [f64; 3],
    rotation: [f64; 4],
    half: [f64; 3],
    next: usize,
    work: Option<Work>,
    keep: Vec<bool>,
    kept: usize,
    stored: [Option<Stored>; 9],
    appends: Vec<RemodelingMutation>,
    assets: Vec<ReconstructionAssetCommit>,
    sparse_changed: bool,
    dense_changed: bool,
}

impl CloudCrop {
    pub fn new(scene: Arc<RemodelingSnapshot>, center: [f64; 3], rotation: [f64; 4], half: [f64; 3]) -> Self {
        Self { scene, center, rotation, half, next: 0, work: None, keep: Vec::new(), kept: 0, stored: Default::default(), appends: Vec::new(), assets: Vec::new(), sparse_changed: false, dense_changed: false }
    }

    /// 📊️ Columns done of all.
    pub fn progress(&self) -> (u64, u64) {
        (self.next as u64, COLUMNS.len() as u64)
    }

    /// 🎨️ The content id of a stored asset.
    fn asset(&self, id: &str) -> Option<String> {
        self.scene.assets.get(id).map(|handle| handle.child_id.as_str().to_string()).filter(|content| self.scene.durable_artifacts.get(content).is_some())
    }

    /// 📖️ Where a column is stored; `None` when the document does not hold it or its cloud keeps every point.
    fn open(&self, column: Column) -> Option<Work> {
        let results = &self.scene.results;
        if column != Column::SparsePoints && column != Column::DensePoints && !(if column.dense() { self.dense_changed } else { self.sparse_changed }) {
            return None;
        }
        let floats = |buffer: &Float32Buffer| match buffer {
            Float32Buffer::Inline { values } => (!values.is_empty()).then(|| (Form::Inline, None, values.iter().flat_map(|value| value.to_le_bytes()).collect::<Vec<u8>>())),
            Float32Buffer::Content { content_id, .. } => Some((Form::Content(RemodelingContentKind::Sparse, None), Some(content_id.clone()), Vec::new())),
        };
        let inline = |bytes: &ByteBuffer| (Form::Inline, None, bytes.0.clone());
        let image = |id: &str, mime: &'static str| self.asset(id).map(|content| (Form::Content(RemodelingContentKind::Image, Some(mime)), Some(content), Vec::new()));
        let sparse = results.sparse.as_ref();
        let dense = results.dense.as_ref();
        let (form, content, data) = match column {
            Column::SparsePoints => floats(&sparse?.points)?,
            Column::SparseColours => inline(sparse?.colors.as_ref()?),
            Column::ColourAsset => image(SPARSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME).filter(|_| sparse.is_some_and(|cloud| cloud.colors.is_none()))?,
            Column::Quality => image(POINT_QUALITY_ASSET_ID, INSPECTION_MIME)?,
            Column::DensePoints => floats(&dense?.positions)?,
            Column::DenseColours => inline(dense?.colors.as_ref()?),
            Column::DenseColourAsset => image(DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME).filter(|_| dense.is_some_and(|cloud| cloud.colors.is_none()))?,
            Column::DenseConfidence => floats(dense?.confidence.as_ref()?)?,
            Column::DenseClasses => inline(dense?.classification.as_ref()?),
        };
        Some(Work { column, form, content, leaf: 0, data, at: 0, out: Vec::new(), written: 0, leaves: Vec::new(), digest: RemodelingContentDigest::default() })
    }

    /// ⏭️ One bounded unit; `false` once every column is rewritten.
    pub fn step(&mut self) -> Option<bool> {
        let Some(mut work) = self.work.take() else {
            let Some(column) = COLUMNS.get(self.next).copied() else { return Some(false) };
            self.work = self.open(column);
            self.next += usize::from(self.work.is_none());
            return Some(true);
        };
        if let Some(content) = &work.content {
            let artifact = self.scene.durable_artifacts.get(content)?;
            if let Some(leaf) = artifact.chunks.get(work.leaf) {
                work.data.extend_from_slice(remodeling_durable_chunk(leaf)?);
                work.leaf += 1;
            } else {
                work.content = None;
            }
            self.work = Some(work);
            return Some(true);
        }
        if work.column == Column::Quality && work.at == 0 && !work.data.is_empty() {
            let rows = decode_point_quality(std::str::from_utf8(&work.data).ok()?)?;
            let kept: Vec<(f32, u16)> = rows.iter().zip(&self.keep).filter(|(_, keep)| **keep).map(|(row, _)| *row).collect();
            work.out = point_quality_text(kept.iter().copied(), kept.len()).map_or_else(Vec::new, String::into_bytes);
            work.data = Vec::new();
            self.work = Some(work);
            return Some(true);
        }
        let stride = work.column.stride();
        let points = matches!(work.column, Column::SparsePoints | Column::DensePoints);
        if points && work.at == 0 {
            self.keep = Vec::with_capacity(work.data.len() / stride);
            self.kept = 0;
        }
        if work.at * stride < work.data.len() {
            for item in work.data[work.at * stride..].chunks_exact(stride).take(EDIT_SLICE) {
                let keep = if points {
                    let point = std::array::from_fn(|axis| f64::from(f32::from_le_bytes([item[axis * 4], item[axis * 4 + 1], item[axis * 4 + 2], item[axis * 4 + 3]])));
                    let keep = inside_box(self.center, self.rotation, self.half, point);
                    self.keep.push(keep);
                    self.kept += usize::from(keep);
                    keep
                } else {
                    self.keep.get(work.at).copied().unwrap_or(false)
                };
                if keep {
                    work.out.extend_from_slice(item);
                }
                work.at += 1;
            }
            if work.at * stride < work.data.len() {
                self.work = Some(work);
                return Some(true);
            }
        }
        if points {
            let changed = self.kept < self.keep.len();
            match work.column {
                Column::SparsePoints => self.sparse_changed = changed,
                _ => self.dense_changed = changed,
            }
            if !changed || self.kept == 0 {
                self.next += 1;
                return Some(true);
            }
        }
        let slot = self.next;
        match work.form {
            Form::Inline => self.stored[slot] = Some(Stored::Inline(work.out)),
            Form::Content(kind, mime) => {
                if work.written < work.out.len() {
                    let width = REMODELING_DURABLE_CHUNK_RAW_BYTES / stride * stride;
                    let leaf = work.out[work.written..work.out.len().min(work.written + width)].to_vec();
                    work.written += leaf.len();
                    work.digest.record(&leaf);
                    work.leaves.push(ByteBuffer(leaf));
                    work.at = work.data.len() / stride;
                    self.work = Some(work);
                    return Some(true);
                }
                if !work.leaves.is_empty() {
                    let content_id = work.digest.content_id(kind);
                    let count = work.leaves.len() as u64;
                    let mut leaves = work.leaves.into_iter();
                    for first in (0..count).step_by(LEAVES_PER_OP) {
                        let chunks = leaves.by_ref().take(LEAVES_PER_OP).collect();
                        self.appends.push(append_content::append_content(AppendContent { content_id: content_id.clone(), kind, mime: mime.map(str::to_string), width: 0, height: 0, first, chunks }));
                    }
                    self.stored[slot] = Some(Stored::Content(content_id, count));
                }
            }
        }
        self.next += 1;
        Some(true)
    }

    /// 🏁️ The clouds and asset bindings the crop leaves behind.
    pub fn finish(mut self) -> CroppedClouds {
        let bound = [(Column::ColourAsset, SPARSE_COLOURS_ASSET_ID), (Column::Quality, POINT_QUALITY_ASSET_ID)];
        let mut take = |column: Column| COLUMNS.iter().position(|known| *known == column).and_then(|at| self.stored[at].take());
        let points = take(Column::SparsePoints);
        let colours = take(Column::SparseColours).and_then(Stored::bytes);
        let sparse = self.sparse_changed.then(|| points.map(|points| SparseCloud { points: points.floats(), colors: colours }));
        if self.sparse_changed {
            for (column, id) in bound {
                if self.scene.assets.get(id).is_some() {
                    let content_id = take(column).and_then(|stored| match stored {
                        Stored::Content(content_id, _) => Some(content_id),
                        Stored::Inline(_) => None,
                    });
                    self.assets.push(ReconstructionAssetCommit { id: id.to_string(), content_id });
                }
            }
        }
        if self.dense_changed && self.scene.assets.get(DENSE_COLOURS_ASSET_ID).is_some() {
            let content_id = take(Column::DenseColourAsset).and_then(|stored| match stored {
                Stored::Content(content_id, _) => Some(content_id),
                Stored::Inline(_) => None,
            });
            self.assets.push(ReconstructionAssetCommit { id: DENSE_COLOURS_ASSET_ID.to_string(), content_id });
        }
        let positions = take(Column::DensePoints);
        let colors = take(Column::DenseColours).and_then(Stored::bytes);
        let confidence = take(Column::DenseConfidence).map(Stored::floats);
        let classification = take(Column::DenseClasses).and_then(Stored::bytes);
        let dense = self.dense_changed.then(|| positions.map(|positions| DenseCloud { positions: positions.floats(), colors, confidence, classification }));
        CroppedClouds { appends: self.appends, sparse, dense, assets: self.assets }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
