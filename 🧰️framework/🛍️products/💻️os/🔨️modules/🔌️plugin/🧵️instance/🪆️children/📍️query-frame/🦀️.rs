//! 📍️ Original-owned scoped child query frame.
use semio_framework_job::StepContext;
use semio_framework_value::retained_clone::RetainedCloneProgress;

/// 🧺️ A preborn owner retains its actual Original construction and resident typed frame together.
pub struct OwnedChildQueryFrame<'a> {
    frame: std::mem::ManuallyDrop<Option<Box<(semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalSourceBinding)>>>,
    admission: semio_framework_job::OriginalConstructionAdmission,
    ready: bool,
}
impl<'a> OwnedChildQueryFrame<'a> {
    /// 🌱️ Creates only the caller-resident control owner; frame allocation is separately admitted.
    pub fn empty() -> Self { Self { frame: std::mem::ManuallyDrop::new(None), admission: Default::default(), ready: false } }
    /// 📏️ Quotes the bounded frame allocation before constructing any value.
    pub fn birth_demand() -> semio_framework_job::OriginalConstructionDemand {
        let bytes = std::mem::size_of::<(semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalSourceBinding)>();
        semio_framework_job::OriginalConstructionDemand { items: 1, copy_bytes: bytes + std::mem::size_of::<Box<(semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalSourceBinding)>>(), capacity_bytes: bytes, release_bytes: 0, depth: 1 }
    }
    /// 👁️ Reports whether a frame candidate is retained by its constructor.
    pub fn has_frame(&self) -> bool { self.frame.is_some() }
    /// 🏁️ Reports that the exact constructor state has retired.
    pub fn admission_is_empty(&self) -> bool { self.admission.terminal_is_empty() }
    /// 🔁️ Resets a ready constructor before retiring its retained Original receipt.
    pub fn reset_admission(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.admission.reset_step(cx) }
    /// ♻️ Retires the exact constructor state retained by this frame owner.
    pub fn close_admission(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.admission.close_step(cx) }
    /// 🏁️ Reports that frame allocation and construction custody have both been released.
    pub fn terminal_is_empty(&self) -> bool { self.frame.is_none() && self.admission.terminal_is_empty() && !self.ready }
    /// ♻️ Returns the resident allocation only after the actual Original caller admits its empty-frame close.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
        if !self.admission.terminal_is_empty() { return Err(ValueError::invariant("child query frame construction is unsettled").into()) }
        let Some(frame) = self.frame.as_ref() else { return Ok(true) };
        if !frame.1.matches(cx) { return Err(ValueError::invariant("child query frame changed its original caller").into()) }
        let bytes = std::mem::size_of::<(semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalSourceBinding)>();
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<(semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalSourceBinding)>>>() + std::mem::size_of::<bool>(), release_bytes: bytes, depth: 1, ..Default::default() };
        semio_framework_job::close_original_quoted_retained_step(cx, demand, 65, |_| {
            let result = if self.frame.as_ref().is_some_and(|frame| frame.0.recipient_is_empty()) {
                drop(self.frame.take());
                self.ready = false;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: bytes, ..Default::default() }))
            } else { Err(ValueError::invariant("child query frame still retains source references")) };
            RetainedWorkOutcome { result, work: 65 }
        })?;
        Ok(self.frame.is_none())
    }
    /// 🎟️ Admits the resident frame for its original caller.
    pub fn admit(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::OriginalConstructionStatus, semio_framework_job::OriginalTurnFailure> {
        let demand = Self::birth_demand();
        let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
        let status = semio_framework_job::admit_original_construction(cx, &mut self.frame, &mut self.admission, demand, 1, |_, _| {
            let frame = Box::new((semio_plugin_decl_surface::ChildRestoreProjection::empty_recipient(), binding));
            semio_framework_value::RetainedWorkOutcome { result: Ok((frame, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })), work: 1 }
        })?;
        if status == semio_framework_job::OriginalConstructionStatus::Ready && !self.ready {
            let quote = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(quote) { return Ok(semio_framework_job::OriginalConstructionStatus::Pending) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.ready = true;
        }
        Ok(status)
    }
    /// 📍️ Borrows the settled frame for its original caller.
    pub fn frame_mut(&mut self, cx: &StepContext<'_>) -> Result<&mut semio_plugin_decl_surface::ChildRestoreProjection<'a>, semio_framework_job::OriginalTurnFailure> {
        if !self.ready || !self.admission.terminal_is_empty() { return Err(semio_framework_value::ValueError::invariant("child query frame construction is unsettled").into()) }
        let frame = self.frame.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("child query frame is closed"))?;
        if !frame.1.matches(cx) { return Err(semio_framework_value::ValueError::invariant("child query frame changed its original caller").into()) }
        Ok(&mut frame.0)
    }
}
impl Drop for OwnedChildQueryFrame<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "child query frame requires paid close") }
}

#[cfg(test)]
mod tests {
    use super::OwnedChildQueryFrame;

    #[test]
    fn empty_frame_matches_neutral_law() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧫️empty.json")).unwrap();
        let owner = OwnedChildQueryFrame::empty();
        assert_eq!(owner.has_frame(), law["hasFrame"].as_bool().unwrap());
        assert_eq!(owner.admission_is_empty(), law["admissionEmpty"].as_bool().unwrap());
        assert_eq!(owner.terminal_is_empty(), law["terminalEmpty"].as_bool().unwrap());
    }
}

