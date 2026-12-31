//! 📷️ Stages a bounded preview trajectory until every selected camera has its captured identity.
use super::{camera_source_identity, CameraSampleCursor, CameraSampleStep, ProvisionalCamera, ProvisionalView};
use super::super::{replace_trajectory, CameraPosePreview, CameraTrajectory, RemodelingMutation, RetainedCloneProgress, ValueError};
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;
use std::mem::size_of;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn receipt(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

/// 🛰️ Holds sampled cameras and the finished mutation until funded handoff or retirement.
#[derive(semio_framework_value::RetireOwned)]
pub(in super::super) struct PreviewPublication {
    cursor: CameraSampleCursor,
    pending: Option<ProvisionalCamera>,
    key: Option<String>,
    poses: Vec<CameraPosePreview>,
    output: Option<RemodelingMutation>,
    spent: bool,
}

impl PreviewPublication {
    /// 📏️ Quotes the frozen sample cursor and resident publication owner.
    pub(in super::super) fn admit_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }
    pub(in super::super) const fn admit_work_demand() -> u64 { 1 }

    /// 📥️ Starts a publication bound to the unchanged original camera map.
    pub(in super::super) fn admit(view: &ProvisionalView, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid("preview publication slot is occupied")); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("preview publication admission lost work")); }
            *output = Some(Self { cursor: CameraSampleCursor::new(view), pending: None, key: None, poses: Vec::new(), output: None, spent: false });
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("preview publication admission work") }
    }

    /// 📷️ Returns the numeric selected camera while its capture is prepared externally.
    pub(in super::super) fn pending_camera(&self) -> Option<ProvisionalCamera> { self.pending }
    pub(in super::super) fn output_ready(&self) -> bool { self.output.is_some() }

    /// 📏️ Quotes the next camera sample or final typed trajectory placement.
    pub(in super::super) fn advance_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.pending.is_some() || self.output.is_some() || self.spent { return Err(invalid("preview publication is not scanning")); }
        if self.cursor.emitted == self.cursor.take {
            return Ok((fixed(size_of::<Option<RemodelingMutation>>() + size_of::<CameraTrajectory>() + size_of::<Vec<CameraPosePreview>>()), 1));
        }
        Ok((self.cursor.demand(), 1))
    }

    /// ⏭️ Scans one original row or finishes the complete replacement mutation.
    pub(in super::super) fn advance(&mut self, view: &ProvisionalView, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(CameraSampleStep, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.cursor.source != camera_source_identity(view) || self.cursor.count != view.cameras.len() { return Err(invalid("preview camera source changed")); }
            let (d, work) = self.advance_demand()?;
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok((CameraSampleStep::Progress, Default::default())); }
            if self.cursor.emitted != self.cursor.take {
                return self.cursor.advance(view, &mut self.pending, effect).result;
            }
            if !effect.performed(work)? { return Err(invalid("preview publication finish lost work")); }
            let poses = std::mem::take(&mut self.poses);
            self.output = Some(replace_trajectory(Some(CameraTrajectory { poses })));
            Ok((CameraSampleStep::Complete, receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("preview publication work") }
    }

    /// 📏️ Quotes the next vector, opaque key or captured-camera placement.
    pub(in super::super) fn accept_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let camera = self.pending.ok_or_else(|| invalid("preview selected camera is absent"))?;
        let total = self.cursor.take;
        if self.poses.capacity() < total {
            if !self.poses.is_empty() { return Err(invalid("preview camera directory changed")); }
            let capacity = total.checked_mul(size_of::<CameraPosePreview>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| invalid("preview camera directory is too large"))?;
            return Ok((RetirementDemand { copy_bytes: size_of::<Vec<CameraPosePreview>>(), capacity_bytes: capacity, depth: 1, ..Default::default() }, 1));
        }
        if self.key.is_none() {
            let length = 4usize + camera.entity.checked_ilog10().unwrap_or(0) as usize + 1;
            return Ok((RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Option<String>>() + length, capacity_bytes: length, depth: 1, ..Default::default() }, 21 + length as u64));
        }
        Ok((fixed(2 * size_of::<CameraPosePreview>() + size_of::<Option<ProvisionalCamera>>() + size_of::<Option<CameraCapture>>() + size_of::<Option<String>>() + size_of::<usize>()), 1))
    }

    /// 📸️ Attaches a captured source before placing its sampled pose in the trajectory.
    pub(in super::super) fn accept(&mut self, entity: u64, capture: &mut Option<CameraCapture>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let result = (|| {
            let (d, work) = self.accept_demand()?;
            if capture.as_ref().is_none_or(|value| value.frame_index != entity as u32) || self.pending.as_ref().is_none_or(|camera| camera.entity != entity) { return Err(invalid("preview capture does not match selected camera")); }
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok((false, Default::default())); }
            if d.capacity_bytes != 0 && effect.actual().is_some() { return Err(invalid("preview allocation marker is occupied")); }
            if !effect.performed(work)? { return Err(invalid("preview camera placement lost work")); }
            let mut progress = receipt(d);
            if self.poses.capacity() < self.cursor.take {
                *effect.actual() = Some(0);
                self.poses.try_reserve_exact(self.cursor.take).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview camera directory allocation failed").with_retained_progress(Default::default()))?;
                let actual = self.poses.capacity().saturating_mul(size_of::<CameraPosePreview>());
                *effect.actual() = Some(actual);
                progress.retained_capacity_bytes = actual;
                if actual > d.capacity_bytes { return Err(invalid("preview camera directory exceeded its quote").with_retained_progress(progress)); }
                return Ok((false, progress));
            }
            if self.key.is_none() {
                let mut digits = [0u8; 20]; let mut index = digits.len(); let mut number = entity;
                loop { index -= 1; digits[index] = b'0' + (number % 10) as u8; number /= 10; if number == 0 { break; } }
                self.key = Some(String::new());
                let key = self.key.as_mut().expect("preview key retained");
                let mut partial = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<String>() + size_of::<Option<String>>(), ..Default::default() };
                *effect.actual() = Some(0);
                key.try_reserve_exact(d.capacity_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview camera key allocation failed").with_retained_progress(partial))?;
                let actual = key.capacity();
                *effect.actual() = Some(actual);
                partial.retained_capacity_bytes = actual;
                if actual > d.capacity_bytes { return Err(invalid("preview camera key exceeded its quote").with_retained_progress(partial)); }
                key.push_str("cam-");
                key.push_str(std::str::from_utf8(&digits[index..]).expect("decimal digits are UTF-8"));
                progress.retained_capacity_bytes = actual;
                return Ok((false, progress));
            }
            let camera = self.pending.take().expect("preview selected camera retained");
            let camera_id = self.key.take().expect("preview key retained");
            let capture = capture.take().expect("preview capture retained");
            self.poses.push(CameraPosePreview { camera_id, rotation_wxyz: camera.rotation_wxyz, translation: camera.translation, capture: Some(capture) });
            Ok((true, progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("preview camera placement work") }
    }

    /// 📏️ Quotes moving the complete mutation out of the resident owner.
    pub(in super::super) fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<RemodelingMutation>>() + size_of::<bool>()) }
    pub(in super::super) const fn take_work_demand() -> u64 { 1 }
    /// 📤️ Hands off the completed trajectory without copying its stored strings.
    pub(in super::super) fn take(&mut self, output: &mut Option<RemodelingMutation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.output.is_none() || output.is_some() { return Err(invalid("preview output is not ready")); }
            let d = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("preview handoff lost work")); }
            *output = self.output.take();
            self.spent = true;
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("preview handoff work") }
    }
}
