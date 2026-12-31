//! 📇️ Validates an exact frozen frame row in one funded turn.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use std::mem::size_of;

/// 🔎️ Borrows the exact source identity while the original snapshot remains retained.
pub struct CaptureSource<'a> { pub stream_id: &'a String, pub frame_index: u32, pub asset_id: &'a String }

/// 🧭️ Carries the source's exact row ordinal rather than searching by a potentially repeated index.
#[derive(Clone, Copy, Debug)]
pub struct CaptureSourceCursor { source: usize, stream: usize, frame_index: u32, row: usize, found: bool, finished: bool }

impl CaptureSourceCursor {
    /// 📏️ Quotes the fixed cursor placement.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    /// 📍️ Binds the cursor to the original snapshot, exact row and solver coordinate.
    pub fn new(source: &RemodelingSnapshot, entity: u64, row: usize) -> Self {
        Self { source: source as *const RemodelingSnapshot as usize, stream: (entity >> 32) as usize, frame_index: entity as u32, row, found: false, finished: false }
    }
    /// 📏️ Quotes one source-row validation and its cursor update.
    pub fn demand(&self) -> RetirementDemand { if self.finished { RetirementDemand::default() } else { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } } }
    /// ⏱️ Validates the exact row; denied work leaves the cursor unchanged.
    pub fn advance(&mut self, source: &RemodelingSnapshot, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(Option<bool>, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.source != source as *const RemodelingSnapshot as usize { return Err(ValueError::invariant("capture source changed")); }
            if self.finished { return Ok((Some(self.found), RetainedCloneProgress::default())); }
            let demand = self.demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok((None, RetainedCloneProgress::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("capture source lost original work")); }
            self.found = source.streams.get(self.stream).and_then(|stream| stream.frames.get(self.row)).is_some_and(|frame| frame.index == self.frame_index);
            self.finished = true;
            Ok((Some(self.found), RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("capture source work boundary") }
    }
    /// 📸️ Borrows the validated fields without allocating; the caller retains the original Source.
    pub fn source<'a>(&self, source: &'a RemodelingSnapshot) -> Result<Option<CaptureSource<'a>>, ValueError> {
        if self.source != source as *const RemodelingSnapshot as usize { return Err(ValueError::invariant("capture source changed")); }
        if !self.finished || !self.found { return Ok(None); }
        let stream = source.streams.get(self.stream).ok_or_else(|| ValueError::invariant("capture stream disappeared"))?;
        let frame = stream.frames.get(self.row).filter(|frame| frame.index == self.frame_index).ok_or_else(|| ValueError::invariant("capture frame disappeared"))?;
        Ok(Some(CaptureSource { stream_id: &stream.id, frame_index: frame.index, asset_id: &frame.asset_id }))
    }
}
