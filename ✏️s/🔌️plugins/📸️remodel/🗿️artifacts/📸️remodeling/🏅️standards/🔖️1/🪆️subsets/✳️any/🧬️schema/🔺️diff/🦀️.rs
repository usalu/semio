//! 🧬️ Remodeling diff schema — sparse typed delta over the artifact: keyed rows per id-keyed collection (streams, assets,
//! cameras, rig, ground control points, frame priors), ordered content rows for the durable chunk store, per-facet params and per-slot
//! results. Every row names exactly the entity and fields it changes; the central applier is the only caller of
//! [`MutationDiff::apply`].

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, ThumbnailBinding, ThumbnailBindingStore};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCalibration;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraTrajectory;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseCloud;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FeatureParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FramePrior;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Placement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RegionBox;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GcpObservation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoProducts;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GroundControlPoint;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::IngestParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MatchParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MotionParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MotionTrackSummary;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QcReportSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingAssetChild, RemodelingAssetStore, RemodelingDurableArtifactStore};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifact;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingMesh, RemodelingComponentAssembly};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RigExtrinsic;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SfmParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SparseCloud;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::VideoSource;
use framework_schema::ArtifactSchema;
use protocol::{ApplyCapability, DiffAlgebra, MutationApplyError, MutationApplyResult, MutationDiff};
use semio_framework_value_derive::{FromValue, ToValue};
use std::cmp::Ordering;

//#region 🔖️Diff
/// 🔺️ Sparse field delta for the remodeling artifact; persistent entries apply via MutationDiff.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.remodel.remodeling")]
pub struct RemodelingDiff {
    #[state(artifact)]
    pub schema: Option<String>,
    #[state(artifact)]
    pub id: Option<String>,
    #[state(artifact)]
    pub streams: Option<RemodelingStreamsDelta>,
    #[state(artifact)]
    pub assets: Option<RemodelingAssetsDelta>,
    #[state(artifact)]
    pub durable_artifacts: Option<RemodelingContentDelta>,
    #[state(artifact)]
    pub calibration: Option<RemodelingCalibrationDelta>,
    #[state(artifact)]
    pub params: Option<RemodelingParamsDiff>,
    #[state(artifact)]
    pub gcps: Option<RemodelingGcpsDelta>,
    #[state(artifact)]
    pub results: Option<RemodelingResultsDiff>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[state(artifact)]
    pub frame_priors: Option<RemodelingFramePriorsDelta>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[state(artifact)]
    pub placement: Option<Placement>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[state(artifact)]
    pub region: Option<RemodelingAssigned<Option<RegionBox>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[state(artifact)]
    pub thumbnail_bindings: Option<RemodelingThumbnailBindingsDelta>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[state(artifact)]
    pub component_assembly: Option<RemodelingAssigned<Option<RemodelingComponentAssembly>>>,
}
//#endregion 🔖️Diff

//#region 🔖️DeltaHelpers
/// 🎯️ An explicitly assigned optional value: wraps the value so assigning `None` stays distinct from leaving the slot untouched on the wire (a bare nested `Option` collapses both to `null`).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingAssigned<T> {
    pub value: T,
}

impl<T> RemodelingAssigned<T> {
    /// 🏗️ Wraps the assigned value.
    pub fn new(value: T) -> Self {
        Self { value }
    }
}

/// 🩹 The patch of a collection whose rows never patch a member (a member is inserted, replaced as a whole record or removed).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct RemodelingNoPatch {}

/// 🗝️ A member of an id-keyed, key-ordered collection: it names its key and knows how to apply, merge and restore its own patch.
pub trait RemodelingEntity<P>: Clone + PartialEq {
    /// 🗝️ The member's key; the collection is kept ordered by it.
    fn key(&self) -> String;
    /// ✍️ Writes the patch's slots into the member and rejects a patch the member cannot take.
    fn write_patch(&mut self, patch: &P) -> Result<(), MutationApplyError>;
    /// 🔁️ The patch that restores this member's value for exactly the slots `patch` names.
    fn restore_patch(&self, patch: &P) -> P;
    /// ➕️ Composes `later` over `patch`: the later value of a slot wins.
    fn merge_patch(patch: &mut P, later: P);
}

/// 🧩 Keyed rows over a key-ordered collection: at most one row per key when they compose (a pair that cannot compose stays as two rows so the sequence keeps being rejected), kept in key order.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingRows<E, P> {
    pub rows: Vec<RemodelingRow<E, P>>,
}

impl<E, P> Default for RemodelingRows<E, P> {
    fn default() -> Self {
        Self { rows: Vec::new() }
    }
}

/// 🧱️ One keyed row: `insert` needs an absent key and lands at the key's ordered position, `replace` swaps a present member whole, `remove` drops a present member, `patch` writes a present member's slots.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "row", rename_all = "camelCase")]
pub enum RemodelingRow<E, P> {
    #[value(rename = "insert", rename_all = "camelCase")]
    Insert { entity: E },
    #[value(rename = "replace", rename_all = "camelCase")]
    Replace { entity: E },
    #[value(rename = "remove", rename_all = "camelCase")]
    Remove { key: String },
    #[value(rename = "patch", rename_all = "camelCase")]
    Patch { key: String, patch: P },
}

impl<E: RemodelingEntity<P>, P> RemodelingRow<E, P> {
    fn key(&self) -> String {
        match self {
            Self::Insert { entity } | Self::Replace { entity } => entity.key(),
            Self::Remove { key } | Self::Patch { key, .. } => key.clone(),
        }
    }
}

/// 🧩 Media-stream collection delta.
pub type RemodelingStreamsDelta = RemodelingRows<MediaStream, MediaStreamPatch>;
/// 🧩 Ground-control-point collection delta.
pub type RemodelingGcpsDelta = RemodelingRows<GroundControlPoint, GroundControlPointPatch>;
/// 🧩 Camera-calibration collection delta.
pub type RemodelingCamerasDelta = RemodelingRows<CameraCalibration, RemodelingNoPatch>;
/// 🧩 Rig-extrinsic collection delta.
pub type RemodelingRigDelta = RemodelingRows<RigExtrinsic, RemodelingNoPatch>;
/// 🧩 Frame-prior collection delta, keyed by asset id.
pub type RemodelingFramePriorsDelta = RemodelingRows<FramePrior, RemodelingNoPatch>;
/// 🧩 Asset-handle collection delta, keyed by asset key.
pub type RemodelingAssetsDelta = RemodelingRows<RemodelingAssetEntry, RemodelingNoPatch>;
/// 🖼️ Thumbnail-binding rows keyed by source identity and recipe.
pub type RemodelingThumbnailBindingsDelta = RemodelingRows<RemodelingThumbnailBindingEntry, RemodelingNoPatch>;

/// 🖼️ One keyed thumbnail binding.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingThumbnailBindingEntry { pub key: String, pub binding: ThumbnailBinding }

impl protocol::RetainedKeyedRow for RemodelingThumbnailBindingEntry {
    fn retained_key(&self) -> &String { &self.key }
}

/// 🖼️ One asset-handle row member: the asset key beside its composed child handle.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingAssetEntry {
    pub key: String,
    pub child: RemodelingAssetChild,
}

impl protocol::RetainedKeyedRow for RemodelingAssetEntry {
    fn retained_key(&self) -> &String { &self.key }
}

/// 📐️ Calibration delta: cameras and rig extrinsics are separate keyed collections.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingCalibrationDelta {
    pub cameras: RemodelingCamerasDelta,
    pub rig: RemodelingRigDelta,
}

/// 🎞️ A multiset of members of an ordered list: `removed` members leave (the first equal one), `added` members enter at their ordered position.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingMembers<T> {
    pub removed: Vec<T>,
    pub added: Vec<T>,
}

impl<T> Default for RemodelingMembers<T> {
    fn default() -> Self {
        Self { removed: Vec::new(), added: Vec::new() }
    }
}

/// 🔢️ A list member with a total order the owning list is kept in.
pub trait RemodelingOrdered: Clone + PartialEq {
    /// 🔢️ The member order.
    fn rank(&self, other: &Self) -> Ordering;
}

impl RemodelingOrdered for FrameRef {
    fn rank(&self, other: &Self) -> Ordering {
        (self.index, &self.asset_id).cmp(&(other.index, &other.asset_id)).then(self.timestamp_ms.total_cmp(&other.timestamp_ms))
    }
}

impl RemodelingOrdered for GcpObservation {
    fn rank(&self, other: &Self) -> Ordering {
        (&self.stream_id, self.frame_index).cmp(&(&other.stream_id, other.frame_index)).then(self.pixel[0].total_cmp(&other.pixel[0])).then(self.pixel[1].total_cmp(&other.pixel[1]))
    }
}

impl<T: RemodelingOrdered> RemodelingMembers<T> {
    fn apply_rows(&self, list: &mut Vec<T>) -> Result<(), MutationApplyError> {
        for member in &self.removed {
            let position = list.iter().position(|item| item == member).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "removed member does not exist").at(["removed"]))?;
            list.remove(position);
        }
        for member in &self.added {
            let position = list.partition_point(|item| item.rank(member) == Ordering::Less);
            list.insert(position, member.clone());
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        for member in later.removed {
            match self.added.iter().position(|added| added == &member) {
                Some(position) => {
                    self.added.remove(position);
                }
                None => self.removed.push(member),
            }
        }
        for member in later.added {
            match self.removed.iter().position(|removed| removed == &member) {
                Some(position) => {
                    self.removed.remove(position);
                }
                None => self.added.push(member),
            }
        }
        self.removed.sort_by(|a, b| a.rank(b));
        self.added.sort_by(|a, b| a.rank(b));
    }

    fn restoring(&self) -> Self {
        Self { removed: self.added.clone(), added: self.removed.clone() }
    }

    fn is_empty(&self) -> bool {
        self.removed.is_empty() && self.added.is_empty()
    }
}

/// 🩹 Sparse media-stream patch: the slots a stream edit owns after creation.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct MediaStreamPatch {
    pub sync_offset_ms: Option<f64>,
    pub source: Option<RemodelingAssigned<Option<VideoSource>>>,
    pub frames: Option<RemodelingMembers<FrameRef>>,
}

/// 🩹 Sparse ground-control-point patch: the slots a point edit owns after creation.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct GroundControlPointPatch {
    pub observations: Option<RemodelingMembers<GcpObservation>>,
}

fn merge_members<T: RemodelingOrdered>(slot: &mut Option<RemodelingMembers<T>>, later: Option<RemodelingMembers<T>>) {
    match (slot.as_mut(), later) {
        (Some(prior), Some(later)) => prior.absorb(later),
        (None, Some(later)) => *slot = Some(later),
        _ => {}
    }
}

impl RemodelingEntity<MediaStreamPatch> for MediaStream {
    fn key(&self) -> String {
        self.id.clone()
    }

    fn write_patch(&mut self, patch: &MediaStreamPatch) -> Result<(), MutationApplyError> {
        if let Some(sync_offset_ms) = patch.sync_offset_ms {
            self.sync_offset_ms = sync_offset_ms;
        }
        if let Some(source) = &patch.source {
            self.source = source.value.clone();
        }
        if let Some(frames) = &patch.frames {
            frames.apply_rows(&mut self.frames).map_err(|error| error.under(["frames"]))?;
        }
        Ok(())
    }

    fn restore_patch(&self, patch: &MediaStreamPatch) -> MediaStreamPatch {
        MediaStreamPatch {
            sync_offset_ms: patch.sync_offset_ms.map(|_| self.sync_offset_ms),
            source: patch.source.as_ref().map(|_| RemodelingAssigned::new(self.source.clone())),
            frames: patch.frames.as_ref().map(RemodelingMembers::restoring),
        }
    }

    fn merge_patch(patch: &mut MediaStreamPatch, later: MediaStreamPatch) {
        if later.sync_offset_ms.is_some() {
            patch.sync_offset_ms = later.sync_offset_ms;
        }
        if later.source.is_some() {
            patch.source = later.source;
        }
        merge_members(&mut patch.frames, later.frames);
    }
}

impl RemodelingEntity<GroundControlPointPatch> for GroundControlPoint {
    fn key(&self) -> String {
        self.id.clone()
    }

    fn write_patch(&mut self, patch: &GroundControlPointPatch) -> Result<(), MutationApplyError> {
        if let Some(observations) = &patch.observations {
            observations.apply_rows(&mut self.observations).map_err(|error| error.under(["observations"]))?;
        }
        Ok(())
    }

    fn restore_patch(&self, patch: &GroundControlPointPatch) -> GroundControlPointPatch {
        GroundControlPointPatch { observations: patch.observations.as_ref().map(RemodelingMembers::restoring) }
    }

    fn merge_patch(patch: &mut GroundControlPointPatch, later: GroundControlPointPatch) {
        merge_members(&mut patch.observations, later.observations);
    }
}

macro_rules! whole_record_entity {
    ($entity:ty, $key:ident) => {
        impl RemodelingEntity<RemodelingNoPatch> for $entity {
            fn key(&self) -> String {
                self.$key.clone()
            }

            fn write_patch(&mut self, _patch: &RemodelingNoPatch) -> Result<(), MutationApplyError> {
                Ok(())
            }

            fn restore_patch(&self, _patch: &RemodelingNoPatch) -> RemodelingNoPatch {
                RemodelingNoPatch {}
            }

            fn merge_patch(_patch: &mut RemodelingNoPatch, _later: RemodelingNoPatch) {}
        }
    };
}

whole_record_entity!(CameraCalibration, id);
whole_record_entity!(RigExtrinsic, camera_id);
whole_record_entity!(FramePrior, asset_id);
whole_record_entity!(RemodelingAssetEntry, key);
whole_record_entity!(RemodelingThumbnailBindingEntry, key);
//#endregion 🔖️DeltaHelpers

//#region 🔖️Rows
impl<E: RemodelingEntity<P>, P: Clone> RemodelingRows<E, P> {
    /// 🧬️ Runs the rows over `items`; private so that only [`MutationDiff::apply`] (the central applier's entry) reaches it.
    fn apply_rows(&self, items: &[E]) -> MutationApplyResult<Vec<E>> {
        let mut next = items.to_vec();
        for (row, entry) in self.rows.iter().enumerate() {
            let at = |field: &str| ["rows".to_string(), row.to_string(), field.to_string()];
            match entry {
                RemodelingRow::Insert { entity } => {
                    let key = entity.key();
                    if next.iter().any(|item| item.key() == key) {
                        return Err(MutationApplyError::new("mutation.apply.duplicate-id", "inserted member key already exists").at(at("entity")));
                    }
                    let position = next.partition_point(|item| item.key() < key);
                    next.insert(position, entity.clone());
                }
                RemodelingRow::Replace { entity } => {
                    let key = entity.key();
                    let position = next.iter().position(|item| item.key() == key).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "replaced member does not exist").at(at("entity")))?;
                    next[position] = entity.clone();
                }
                RemodelingRow::Remove { key } => {
                    let position = next.iter().position(|item| &item.key() == key).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "removed member does not exist").at(at("key")))?;
                    next.remove(position);
                }
                RemodelingRow::Patch { key, patch } => {
                    let member = next.iter_mut().find(|item| &item.key() == key).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "patched member does not exist").at(at("key")))?;
                    member.write_patch(patch).map_err(|error| error.under(["rows".to_string(), row.to_string(), "patch".to_string()]))?;
                }
            }
        }
        Ok(next)
    }

    /// ➕️ Sequentially composes `later` after `self` per key: insert∘replace and insert∘patch stay an insert, insert∘remove cancels, replace∘replace and replace∘patch stay a replace, replace∘remove and patch∘remove are a remove, remove∘insert is a replace, patch∘patch merges, patch∘replace is the replace; an impossible pair stays as two rows.
    pub fn absorb(&mut self, later: Self) {
        for row in later.rows {
            let key = row.key();
            let Some(position) = self.rows.iter().position(|prior| prior.key() == key) else {
                self.rows.push(row);
                continue;
            };
            match coalesce_rows(&self.rows[position], row) {
                Ok(Some(merged)) => self.rows[position] = merged,
                Ok(None) => {
                    self.rows.remove(position);
                }
                Err(rejected) => self.rows.push(rejected),
            }
        }
        self.rows.sort_by_key(|row| row.key());
    }

    /// 🔁️ The negative delta, read key by key from `base`: an insert is undone by a remove, a replace by replacing the base member back, a remove by re-inserting the base member, a patch by the slots the base member holds; rows kept in key order.
    pub fn inverse_rows(&self, base: &[E]) -> Self {
        let held = |key: &str| base.iter().find(|item| item.key() == key);
        let mut undo: Vec<RemodelingRow<E, P>> = self
            .rows
            .iter()
            .filter_map(|entry| match entry {
                RemodelingRow::Insert { entity } => Some(RemodelingRow::Remove { key: entity.key() }),
                RemodelingRow::Replace { entity } => held(&entity.key()).map(|prior| RemodelingRow::Replace { entity: prior.clone() }),
                RemodelingRow::Remove { key } => held(key).map(|prior| RemodelingRow::Insert { entity: prior.clone() }),
                RemodelingRow::Patch { key, patch } => held(key).map(|member| RemodelingRow::Patch { key: key.clone(), patch: member.restore_patch(patch) }),
            })
            .collect();
        undo.sort_by_key(|row| row.key());
        Self { rows: undo }
    }

    /// 🕳️ Whether the delta names no row.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

fn coalesce_rows<E: RemodelingEntity<P>, P: Clone>(earlier: &RemodelingRow<E, P>, later: RemodelingRow<E, P>) -> Result<Option<RemodelingRow<E, P>>, RemodelingRow<E, P>> {
    use RemodelingRow::{Insert, Patch, Remove, Replace};
    match (earlier, later) {
        (Insert { .. }, Replace { entity }) => Ok(Some(Insert { entity })),
        (Insert { entity }, Patch { patch, .. }) => {
            let mut patched = entity.clone();
            match patched.write_patch(&patch) {
                Ok(()) => Ok(Some(Insert { entity: patched })),
                Err(_) => Err(Patch { key: entity.key(), patch }),
            }
        }
        (Insert { .. }, Remove { .. }) => Ok(None),
        (Replace { .. }, Replace { entity }) => Ok(Some(Replace { entity })),
        (Replace { entity }, Patch { patch, .. }) => {
            let mut patched = entity.clone();
            match patched.write_patch(&patch) {
                Ok(()) => Ok(Some(Replace { entity: patched })),
                Err(_) => Err(Patch { key: entity.key(), patch }),
            }
        }
        (Replace { entity }, Remove { .. }) => Ok(Some(Remove { key: entity.key() })),
        (Remove { .. }, Insert { entity }) => Ok(Some(Replace { entity })),
        (Patch { key, patch: first }, Patch { patch: second, .. }) => {
            let mut merged = first.clone();
            E::merge_patch(&mut merged, second);
            Ok(Some(Patch { key: key.clone(), patch: merged }))
        }
        (Patch { .. }, Replace { entity }) => Ok(Some(Replace { entity })),
        (Patch { key, .. }, Remove { .. }) => Ok(Some(Remove { key: key.clone() })),
        (_, rejected) => Err(rejected),
    }
}
//#endregion 🔖️Rows

//#region 🔖️Content
/// 📦️ The presentation a durable content artifact is created with.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingContentHeader {
    pub kind: String,
    pub mime: Option<String>,
    pub width: u32,
    pub height: u32,
}

/// 📦️ Ordered row delta over the durable content store: a row appends leaves to one content artifact or truncates it.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingContentDelta {
    pub rows: Vec<RemodelingContentRow>,
}

/// 📦️ One content row. `append` with a `header` creates an absent artifact, without one it extends a present artifact; `truncate` keeps the first `from` leaves and removes the artifact when `from` is `0`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "row", rename_all = "camelCase")]
pub enum RemodelingContentRow {
    #[value(rename = "append", rename_all = "camelCase")]
    Append { id: String, header: Option<RemodelingContentHeader>, chunks: Vec<ByteBuffer> },
    #[value(rename = "truncate", rename_all = "camelCase")]
    Truncate { id: String, from: u64 },
}

impl RemodelingContentRow {
    /// 🪪 The content artifact the row addresses.
    pub fn id(&self) -> &String {
        match self {
            Self::Append { id, .. } | Self::Truncate { id, .. } => id,
        }
    }
}

impl RemodelingContentDelta {
    /// 🏗️ The rows that bring a whole artifact into existence.
    pub fn create(id: &str, artifact: &RemodelingDurableArtifact) -> RemodelingContentRow {
        RemodelingContentRow::Append { id: id.to_string(), header: Some(RemodelingContentHeader { kind: artifact.kind.clone(), mime: artifact.mime.clone(), width: artifact.width, height: artifact.height }), chunks: artifact.chunks.clone() }
    }

    fn apply_rows(&self, store: &RemodelingDurableArtifactStore) -> MutationApplyResult<RemodelingDurableArtifactStore> {
        let mut next = store.clone();
        for (row, entry) in self.rows.iter().enumerate() {
            let at = |field: &str| ["rows".to_string(), row.to_string(), field.to_string()];
            match entry {
                RemodelingContentRow::Append { id, header: Some(header), chunks } => {
                    if next.get(id).is_some() {
                        return Err(MutationApplyError::new("mutation.apply.duplicate-id", "created content already exists").at(at("id")));
                    }
                    next.cold_insert(id.clone(), RemodelingDurableArtifact { kind: header.kind.clone(), mime: header.mime.clone(), width: header.width, height: header.height, chunks: chunks.clone() });
                }
                RemodelingContentRow::Append { id, header: None, chunks } => {
                    let mut artifact = next.cold_remove(id).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "extended content does not exist").at(at("id")))?;
                    artifact.chunks.extend(chunks.iter().cloned());
                    next.cold_insert(id.clone(), artifact);
                }
                RemodelingContentRow::Truncate { id, from } => {
                    let mut artifact = next.cold_remove(id).ok_or_else(|| MutationApplyError::new("mutation.apply.missing-target", "truncated content does not exist").at(at("id")))?;
                    let keep = usize::try_from(*from).ok().filter(|keep| *keep < artifact.chunks.len()).ok_or_else(|| MutationApplyError::new("mutation.apply.invalid-base", "truncation point is not inside the stored leaves").at(at("from")))?;
                    if keep != 0 {
                        artifact.chunks.truncate(keep);
                        next.cold_insert(id.clone(), artifact);
                    }
                }
            }
        }
        Ok(next)
    }

    /// ➕️ Sequentially composes `later` after `self` into the canonical order: rows of different artifacts commute and are ordered by artifact id, contiguous appends to one artifact merge and a deeper truncation replaces a shallower one directly before it.
    pub fn absorb(&mut self, later: Self) {
        for row in later.rows {
            let at = self.rows.iter().rposition(|prior| prior.id() <= row.id()).map_or(0, |position| position + 1);
            match (self.rows[..at].last_mut(), &row) {
                (Some(RemodelingContentRow::Append { id, chunks, .. }), RemodelingContentRow::Append { id: later_id, header: None, chunks: more }) if id == later_id => chunks.extend(more.iter().cloned()),
                (Some(RemodelingContentRow::Truncate { id, from }), RemodelingContentRow::Truncate { id: later_id, from: deeper }) if id == later_id && deeper < from => *from = *deeper,
                _ => self.rows.insert(at, row),
            }
        }
    }

    /// 🔁️ The negative delta, read row by row: an `append` that creates is undone by truncating to zero, an `append` that extends by truncating to the length it started from, a `truncate` by re-appending the base leaves it cut (or re-creating the base artifact when it removed it); in reverse order. The length a row starts from is the base length for the first row of an artifact and is carried through the earlier rows of the same artifact after that.
    pub fn inverse_rows(&self, base: &RemodelingDurableArtifactStore) -> Self {
        let mut undo: Vec<RemodelingContentRow> = Vec::new();
        for (position, entry) in self.rows.iter().enumerate() {
            let id = entry.id();
            let earlier = self.rows[..position].iter().filter(|prior| prior.id() == id);
            let started = earlier.fold(base.get(id).map(|artifact| artifact.chunks.len() as u64), |length, prior| match prior {
                RemodelingContentRow::Append { header: Some(_), chunks, .. } => Some(chunks.len() as u64),
                RemodelingContentRow::Append { header: None, chunks, .. } => length.map(|length| length + chunks.len() as u64),
                RemodelingContentRow::Truncate { from: 0, .. } => None,
                RemodelingContentRow::Truncate { from, .. } => Some(*from),
            });
            match entry {
                RemodelingContentRow::Append { header: Some(_), .. } => undo.push(RemodelingContentRow::Truncate { id: id.clone(), from: 0 }),
                RemodelingContentRow::Append { header: None, .. } => undo.push(RemodelingContentRow::Truncate { id: id.clone(), from: started.unwrap_or_default() }),
                RemodelingContentRow::Truncate { from, .. } => {
                    let first = !self.rows[..position].iter().any(|prior| prior.id() == id);
                    if let (true, Some(artifact)) = (first, base.get(id)) {
                        undo.push(match *from {
                            0 => Self::create(id, artifact),
                            keep => RemodelingContentRow::Append { id: id.clone(), header: None, chunks: artifact.chunks[usize::try_from(keep).unwrap_or(usize::MAX).min(artifact.chunks.len())..].to_vec() },
                        });
                    }
                }
            }
        }
        undo.reverse();
        Self { rows: undo }
    }

    /// 🕳️ Whether the delta names no row.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}
//#endregion 🔖️Content

//#region 🔖️Params
/// ⚙️ Sparse reconstruction-parameter delta: each slot replaces one whole pipeline-stage facet.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingParamsDiff {
    pub ingest: Option<IngestParams>,
    pub feature: Option<FeatureParams>,
    pub matching: Option<MatchParams>,
    pub sfm: Option<SfmParams>,
    pub dense: Option<DenseParams>,
    pub mesh: Option<MeshParams>,
    pub motion: Option<MotionParams>,
    pub geo: Option<GeoParams>,
}

macro_rules! facet_algebra {
    ($($slot:ident),+) => {
        impl RemodelingParamsDiff {
            fn apply_rows(&self, params: &mut semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams) {
                $(if let Some(facet) = &self.$slot {
                    params.$slot = facet.clone();
                })+
            }

            fn absorb(&mut self, later: Self) {
                $(if later.$slot.is_some() {
                    self.$slot = later.$slot;
                })+
            }

            /// 🔁️ The delta that restores `base` for exactly the facets this delta names.
            pub fn restoring(&self, base: &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams) -> Self {
                Self { $($slot: self.$slot.as_ref().map(|_| base.$slot.clone()),)+ }
            }

            /// 🕳️ Whether the delta names no facet.
            pub fn is_empty(&self) -> bool {
                $(self.$slot.is_none())&&+
            }
        }
    };
}

facet_algebra!(ingest, feature, matching, sfm, dense, mesh, motion, geo);

#[path = "🧳️retained/⚙️params/🦀️.rs"]
mod retained_parameter_ownership;
pub use retained_parameter_ownership::fields as retained_params;

#[path = "🧳️retained/🧺️rows-buffer/🦀️.rs"]
mod owned_rows_buffer;

#[path = "🧳️retained/🧱️rows-edit/🦀️.rs"]
mod owned_rows_edit;

#[path = "🧳️retained/🦀️.rs"]
mod retained_apply;
pub use retained_apply::RemodelingApply;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod retained_test_support;
//#endregion 🔖️Params

//#region 🔖️Results
/// 📦️ Sparse reconstruction-results delta: each slot replaces one result sub-payload as a whole.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingResultsDiff {
    pub sparse: Option<RemodelingAssigned<Option<SparseCloud>>>,
    pub dense: Option<RemodelingAssigned<Option<DenseCloud>>>,
    pub mesh: Option<RemodelingMesh>,
    pub trajectory: Option<RemodelingAssigned<Option<CameraTrajectory>>>,
    pub tracks: Option<Vec<MotionTrackSummary>>,
    pub geo: Option<RemodelingAssigned<Option<GeoProducts>>>,
    pub qc: Option<RemodelingAssigned<Option<QcReportSnapshot>>>,
}

impl RemodelingResultsDiff {
    fn apply_rows(&self, results: &mut semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionResults) {
        if let Some(sparse) = &self.sparse {
            results.sparse = sparse.value.clone();
        }
        if let Some(dense) = &self.dense {
            results.dense = dense.value.clone();
        }
        if let Some(mesh) = &self.mesh {
            results.mesh = mesh.clone();
        }
        if let Some(trajectory) = &self.trajectory {
            results.trajectory = trajectory.value.clone();
        }
        if let Some(tracks) = &self.tracks {
            results.tracks = tracks.clone();
        }
        if let Some(geo) = &self.geo {
            results.geo = geo.value.clone();
        }
        if let Some(qc) = &self.qc {
            results.qc = qc.value.clone();
        }
    }

    fn absorb(&mut self, later: Self) {
        macro_rules! take {
            ($($slot:ident),+) => {
                $(if later.$slot.is_some() {
                    self.$slot = later.$slot;
                })+
            };
        }
        take!(sparse, dense, mesh, trajectory, tracks, geo, qc);
    }

    /// 🔁️ The delta that restores `base` for exactly the slots this delta names.
    pub fn restoring(&self, base: &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionResults) -> Self {
        Self {
            sparse: self.sparse.as_ref().map(|_| RemodelingAssigned::new(base.sparse.clone())),
            dense: self.dense.as_ref().map(|_| RemodelingAssigned::new(base.dense.clone())),
            mesh: self.mesh.as_ref().map(|_| base.mesh.clone()),
            trajectory: self.trajectory.as_ref().map(|_| RemodelingAssigned::new(base.trajectory.clone())),
            tracks: self.tracks.as_ref().map(|_| base.tracks.clone()),
            geo: self.geo.as_ref().map(|_| RemodelingAssigned::new(base.geo.clone())),
            qc: self.qc.as_ref().map(|_| RemodelingAssigned::new(base.qc.clone())),
        }
    }

    /// 🕳️ Whether the delta names no slot.
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}
//#endregion 🔖️Results

//#region 🔖️Builders
impl RemodelingDiff {
    /// 🏗️ A diff carrying the given stream rows.
    pub fn stream_rows(rows: Vec<RemodelingRow<MediaStream, MediaStreamPatch>>) -> Self {
        Self { streams: Some(RemodelingRows { rows }), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given ground-control-point rows.
    pub fn gcp_rows(rows: Vec<RemodelingRow<GroundControlPoint, GroundControlPointPatch>>) -> Self {
        Self { gcps: Some(RemodelingRows { rows }), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given camera-calibration rows.
    pub fn camera_rows(rows: Vec<RemodelingRow<CameraCalibration, RemodelingNoPatch>>) -> Self {
        Self { calibration: Some(RemodelingCalibrationDelta { cameras: RemodelingRows { rows }, rig: RemodelingRows::default() }), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given rig-extrinsic rows.
    pub fn rig_rows(rows: Vec<RemodelingRow<RigExtrinsic, RemodelingNoPatch>>) -> Self {
        Self { calibration: Some(RemodelingCalibrationDelta { cameras: RemodelingRows::default(), rig: RemodelingRows { rows } }), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given frame-prior rows.
    pub fn frame_prior_rows(rows: Vec<RemodelingRow<FramePrior, RemodelingNoPatch>>) -> Self {
        Self { frame_priors: Some(RemodelingRows { rows }), ..Default::default() }
    }

    /// 🏗️ A diff assigning the placement.
    pub fn placement_assigned(placement: Placement) -> Self {
        Self { placement: Some(placement), ..Default::default() }
    }

    /// 🏗️ A diff assigning the region, `None` for the whole scene.
    pub fn region_assigned(region: Option<RegionBox>) -> Self {
        Self { region: Some(RemodelingAssigned::new(region)), ..Default::default() }
    }

    /// 🧩️ A diff assigning or clearing the reusable component assembly.
    pub fn component_assembly_assigned(assembly: Option<RemodelingComponentAssembly>) -> Self {
        Self { component_assembly: Some(RemodelingAssigned::new(assembly)), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given asset-handle rows.
    pub fn asset_rows(rows: Vec<RemodelingRow<RemodelingAssetEntry, RemodelingNoPatch>>) -> Self {
        Self { assets: Some(RemodelingRows { rows }), ..Default::default() }
    }

    /// 🏗️ A diff carrying the given content rows.
    pub fn content_rows(rows: Vec<RemodelingContentRow>) -> Self {
        Self { durable_artifacts: Some(RemodelingContentDelta { rows }), ..Default::default() }
    }
}
//#endregion 🔖️Builders

//#region 🔖️Apply
fn asset_entries(assets: &RemodelingAssetStore) -> Vec<RemodelingAssetEntry> {
    assets.iter().map(|(key, child)| RemodelingAssetEntry { key: key.clone(), child: child.clone() }).collect()
}

fn asset_map(entries: Vec<RemodelingAssetEntry>) -> RemodelingAssetStore {
    entries.into_iter().map(|entry| (entry.key, entry.child)).collect()
}

fn thumbnail_entries(bindings: &ThumbnailBindingStore) -> Vec<RemodelingThumbnailBindingEntry> {
    bindings.iter().map(|(key, binding)| RemodelingThumbnailBindingEntry { key: key.clone(), binding: binding.clone() }).collect()
}

fn thumbnail_map(entries: Vec<RemodelingThumbnailBindingEntry>) -> ThumbnailBindingStore {
    entries.into_iter().map(|entry| (entry.key, entry.binding)).collect()
}

fn absorb_rows<E: RemodelingEntity<P>, P: Clone>(slot: &mut Option<RemodelingRows<E, P>>, later: Option<RemodelingRows<E, P>>) {
    match (slot.as_mut(), later) {
        (Some(prior), Some(later)) => prior.absorb(later),
        (None, Some(later)) => *slot = Some(later),
        _ => {}
    }
}

fn nonempty<T>(delta: T, is_empty: impl Fn(&T) -> bool) -> Option<T> {
    (!is_empty(&delta)).then_some(delta)
}

impl MutationDiff<RemodelingSnapshot> for RemodelingDiff {}

impl protocol::ColdMutationDiff<RemodelingSnapshot> for RemodelingDiff {
    fn absorb(&mut self, other: Self) {
        if other.schema.is_some() {
            self.schema = other.schema;
        }
        if other.id.is_some() {
            self.id = other.id;
        }
        absorb_rows(&mut self.streams, other.streams);
        absorb_rows(&mut self.assets, other.assets);
        absorb_rows(&mut self.thumbnail_bindings, other.thumbnail_bindings);
        absorb_rows(&mut self.gcps, other.gcps);
        absorb_rows(&mut self.frame_priors, other.frame_priors);
        if other.placement.is_some() {
            self.placement = other.placement;
        }
        if other.region.is_some() {
            self.region = other.region;
        }
        if other.component_assembly.is_some() {
            self.component_assembly = other.component_assembly;
        }
        if let Some(later) = other.durable_artifacts {
            self.durable_artifacts.get_or_insert_with(Default::default).absorb(later);
        }
        match (self.calibration.as_mut(), other.calibration) {
            (Some(prior), Some(later)) => {
                prior.cameras.absorb(later.cameras);
                prior.rig.absorb(later.rig);
            }
            (None, Some(later)) => self.calibration = Some(later),
            _ => {}
        }
        match (self.params.as_mut(), other.params) {
            (Some(prior), Some(later)) => prior.absorb(later),
            (None, Some(later)) => self.params = Some(later),
            _ => {}
        }
        match (self.results.as_mut(), other.results) {
            (Some(prior), Some(later)) => prior.absorb(later),
            (None, Some(later)) => self.results = Some(later),
            _ => {}
        }
    }

    fn apply(&self, unpublished: &mut RemodelingSnapshot, _capability: ApplyCapability) -> MutationApplyResult<()> {
        let streams = self.streams.as_ref().filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&unpublished.streams).map_err(|error| error.under(["streams"]))).transpose()?;
        let assets = self.assets.as_ref().filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&asset_entries(&unpublished.assets)).map(asset_map).map_err(|error| error.under(["assets"]))).transpose()?;
        let thumbnail_bindings = self.thumbnail_bindings.as_ref().filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&thumbnail_entries(&unpublished.thumbnail_bindings)).map(thumbnail_map).map_err(|error| error.under(["thumbnailBindings"]))).transpose()?;
        let direct_content = self.durable_artifacts.as_ref().and_then(|delta| match delta.rows.as_slice() {
            [RemodelingContentRow::Append { id, header: None, chunks }] if unpublished.durable_artifacts.get(id).is_some() => Some((id, chunks)),
            _ => None,
        });
        let durable_artifacts = self.durable_artifacts.as_ref().filter(|delta| !delta.is_empty() && direct_content.is_none())
            .map(|delta| delta.apply_rows(&unpublished.durable_artifacts).map_err(|error| error.under(["durableArtifacts"]))).transpose()?;
        let cameras = self.calibration.as_ref().map(|delta| &delta.cameras).filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&unpublished.calibration.cameras).map_err(|error| error.under(["calibration", "cameras"]))).transpose()?;
        let rig = self.calibration.as_ref().map(|delta| &delta.rig).filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&unpublished.calibration.rig).map_err(|error| error.under(["calibration", "rig"]))).transpose()?;
        let gcps = self.gcps.as_ref().filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&unpublished.gcps).map_err(|error| error.under(["gcps"]))).transpose()?;
        let frame_priors = self.frame_priors.as_ref().filter(|delta| !delta.is_empty())
            .map(|delta| delta.apply_rows(&unpublished.frame_priors).map_err(|error| error.under(["framePriors"]))).transpose()?;

        if let Some((id, chunks)) = direct_content {
            unpublished.durable_artifacts.get_mut(id).expect("validated content entry").chunks.extend(chunks.iter().cloned());
        }
        if let Some(schema) = &self.schema {
            unpublished.schema = schema.clone();
        }
        if let Some(id) = &self.id {
            unpublished.id = id.clone();
        }
        if let Some(streams) = streams {
            unpublished.streams = streams;
        }
        if let Some(assets) = assets {
            unpublished.assets = assets;
        }
        if let Some(thumbnail_bindings) = thumbnail_bindings {
            unpublished.thumbnail_bindings = thumbnail_bindings;
        }
        if let Some(durable_artifacts) = durable_artifacts {
            unpublished.durable_artifacts = durable_artifacts;
        }
        if let Some(cameras) = cameras {
            unpublished.calibration.cameras = cameras;
        }
        if let Some(rig) = rig {
            unpublished.calibration.rig = rig;
        }
        if let Some(params) = &self.params {
            params.apply_rows(&mut unpublished.params);
        }
        if let Some(gcps) = gcps {
            unpublished.gcps = gcps;
        }
        if let Some(results) = &self.results {
            results.apply_rows(&mut unpublished.results);
        }
        if let Some(frame_priors) = frame_priors {
            unpublished.frame_priors = frame_priors;
        }
        if let Some(placement) = &self.placement {
            unpublished.placement = placement.clone();
        }
        if let Some(region) = &self.region {
            unpublished.region = region.value.clone();
        }
        if let Some(assembly) = &self.component_assembly {
            unpublished.component_assembly = assembly.value.clone();
        }
        Ok(())
    }
}

impl DiffAlgebra<RemodelingSnapshot> for RemodelingDiff {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl protocol::ColdDiffAlgebra<RemodelingSnapshot> for RemodelingDiff {
    fn inverse(&self, base: &RemodelingSnapshot) -> Self {
        Self {
            schema: self.schema.as_ref().map(|_| base.schema.clone()),
            id: self.id.as_ref().map(|_| base.id.clone()),
            streams: self.streams.as_ref().map(|delta| delta.inverse_rows(&base.streams)),
            assets: self.assets.as_ref().map(|delta| delta.inverse_rows(&asset_entries(&base.assets))),
            durable_artifacts: self.durable_artifacts.as_ref().map(|delta| delta.inverse_rows(&base.durable_artifacts)),
            calibration: self.calibration.as_ref().map(|delta| RemodelingCalibrationDelta { cameras: delta.cameras.inverse_rows(&base.calibration.cameras), rig: delta.rig.inverse_rows(&base.calibration.rig) }),
            params: self.params.as_ref().map(|params| params.restoring(&base.params)),
            gcps: self.gcps.as_ref().map(|delta| delta.inverse_rows(&base.gcps)),
            results: self.results.as_ref().map(|results| results.restoring(&base.results)),
            frame_priors: self.frame_priors.as_ref().map(|delta| delta.inverse_rows(&base.frame_priors)),
            placement: self.placement.as_ref().map(|_| base.placement.clone()),
            region: self.region.as_ref().map(|_| RemodelingAssigned::new(base.region.clone())),
            thumbnail_bindings: self.thumbnail_bindings.as_ref().map(|delta| delta.inverse_rows(&thumbnail_entries(&base.thumbnail_bindings))),
            component_assembly: self.component_assembly.as_ref().map(|_| RemodelingAssigned::new(base.component_assembly.clone())),
        }
    }
}
//#endregion 🔖️Apply

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
//#endregion 🔁️Re-exports

//#region 🚪️Codec
impl semio_os_kernel::DiffBinary for RemodelingDiff {
    fn encode_diff(&self) -> Result<Vec<u8>, semio_os_kernel::ProtocolError> {
        Ok(semio_os_kernel::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_diff(bytes: &[u8]) -> Result<Self, semio_os_kernel::ProtocolError> {
        let value = semio_os_kernel::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail: error.to_string() })?;
        semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail: error.to_string() })
    }
}

impl semio_os_kernel::DiffText for RemodelingDiff {
    fn print_diff(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }
    fn parse_diff(text: &str) -> Result<Self, semio_os_kernel::__diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_os_kernel::__diagnostic::TextError::from_value_error(error, semio_os_kernel::__diagnostic::TextSpan::at(1, 1)))
    }
}
//#endregion 🚪️Codec

//#region 🔖️Leaves
/// 🧾️ The diff facet's five format leaves.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🔖️Leaves
