//! 🔢 Paid ordered numeric cache assembly from independently authenticated answers.

use super::{DirectReferenceWork, NumericEvaluationStatus, NumericPreview, OriginalTurnFailure, OriginalWorksheetRead, RetirementDemand, StepContext, ValueError, XlsxSnapshot, Arc, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, receive_original_retained_work, size_of};
use super::cache::ArrayCacheRows;
use semio_framework_value::ValueRefusalKind;
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::parser::NumericValue;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;

/// 📦 An ordered numeric sink; its caller must separately prove each answer's destination.
pub struct OrderedNumericRows {
    binding: OriginalSourceBinding,
    lease: (usize, u16, u64),
    snapshot: usize,
    count: usize,
    rows: Option<Vec<XlsxCellValue>>,
    published: bool,
    settled: bool,
}

impl Drop for OrderedNumericRows {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.rows.is_none(), "ordered numeric rows need paid retirement");
    }
}

impl OrderedNumericRows {
    /// 📏 Quotes the fixed source-bound owner.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🎟 Binds a nonempty finite row budget to the original issued snapshot.
    pub fn receive(read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, count: usize, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if count == 0 || count.checked_mul(size_of::<XlsxCellValue>()).is_none() || output.is_some() || !read.matches_turn(cx) || !read.matches(generation, revision, owner) {
            return Err(ValueError::invariant("ordered numeric rows require a finite original source").into());
        }
        let lease = read.lease().ok_or_else(|| ValueError::invariant("ordered numeric rows lease missing"))?;
        let binding = OriginalSourceBinding::borrow(cx);
        let snapshot = std::ptr::from_ref(read.snapshot()) as usize;
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = Some(Self { binding, lease, snapshot, count, rows: None, published: false, settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }

    fn source(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> bool {
        self.binding.matches(cx) && read.matches_turn(cx) && read.lease() == Some(self.lease) && std::ptr::from_ref(read.snapshot()) as usize == self.snapshot
    }

    /// 🔢 Reports the number of source-authenticated answers appended so far.
    pub fn len(&self) -> usize { self.rows.as_ref().map_or(0, Vec::len) }

    /// 🫙 Reports whether no answers have been appended.
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// ✅ Reports whether the exact budget has been assembled.
    pub fn is_complete(&self) -> bool { self.settled && !self.published && self.len() == self.count }

    /// 📤 Reports whether the complete cache field was transferred.
    pub fn is_published(&self) -> bool { self.settled && self.published }

    /// 🔎 Reports an allocation still owned by an unpublished sink.
    pub fn has_unpublished_storage(&self) -> bool { !self.published && self.rows.is_some() }

    /// 📏 Quotes either the sole backing allocation or one numeric element.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.settled { return Err(ValueError::invariant("ordered numeric rows are unavailable")); }
        if self.published { return Ok(Default::default()); }
        let capacity_bytes = if self.rows.is_none() { self.count.checked_mul(size_of::<XlsxCellValue>()).ok_or_else(|| ValueError::invariant("ordered numeric rows overflow"))? } else { 0 };
        Ok(RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<XlsxCellValue>(), capacity_bytes, depth: 1, ..Default::default() })
    }

    /// ⏭ Allocates once or appends exactly one authenticated finite numeric answer.
    pub fn advance(&mut self, work: &DirectReferenceWork, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, preview: &NumericPreview, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.append_authenticated(read, generation, revision, owner, cx, |cx| {
            let answer = work.authenticated_answer(read, generation, revision, owner, preview, cx)?;
            let NumericEvaluationStatus::Value(NumericValue::Number(number)) = answer else {
                return Err(ValueError::invariant("ordered numeric rows require a numeric answer"));
            };
            Ok(number)
        })
    }

    /// 📚 Appends the next value from a source-bound worksheet range traversal.
    pub fn append_range_value(&mut self, reader: &super::range_reader::OrderedRangeReader, source: &super::range_reader::RangeRead<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let ordinal = self.len() as u64;
        self.append_authenticated(source.read, source.generation, source.revision, source.owner, cx, |cx| reader.number(source, ordinal, cx))
    }

    fn append_authenticated(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>, number: impl Fn(&StepContext<'_>) -> Result<f64, ValueError>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.source(read, cx) || !read.matches(generation, revision, owner) || !self.settled || self.published { return Err(ValueError::invariant("ordered numeric rows source changed").into()); }
        let expected = number(cx)?;
        if !expected.is_finite() || self.rows.as_ref().is_some_and(|rows| rows.len() >= self.count) { return Err(ValueError::invariant("ordered numeric rows are complete or nonfinite").into()); }
        let demand = self.demand()?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work_units)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !self.source(read, cx) || number(cx)?.to_bits() != expected.to_bits() { return Err(ValueError::invariant("ordered numeric answer changed")); }
            self.settled = false;
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if self.rows.is_none() {
                if effect.actual().is_some() { return Err(ValueError::invariant("ordered numeric allocation marker occupied").with_retained_progress(progress)); }
                *effect.actual() = Some(0);
                let mut rows = Vec::new();
                let allocation = rows.try_reserve_exact(self.count);
                let actual = rows.capacity().checked_mul(size_of::<XlsxCellValue>()).ok_or_else(|| ValueError::invariant("ordered numeric allocation overflow").with_retained_progress(progress))?;
                *effect.actual() = Some(actual);
                progress.retained_capacity_bytes = actual;
                let failed = allocation.is_err() || actual > demand.capacity_bytes || rows.capacity() < self.count;
                if actual != 0 { self.rows = Some(rows); }
                if failed { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "ordered numeric allocation refused").with_retained_progress(progress)); }
            } else {
                self.rows.as_mut().expect("rows checked").push(XlsxCellValue::Number(if expected == 0.0 { 0.0 } else { expected }));
            }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: work_units })?;
        self.settled = true;
        Ok(self.rows.as_ref().is_some_and(|rows| rows.len() == self.count))
    }

    /// 📏 Quotes the finished cache field handoff.
    pub fn publish_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<ArrayCacheRows>>() + size_of::<Option<Vec<XlsxCellValue>>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 📤 Transfers all rows only after the exact count has been assembled.
    pub fn publish(&mut self, read: &OriginalWorksheetRead, output: &mut Option<ArrayCacheRows>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.source(read, cx) || !read.current() || !self.settled || self.published || output.is_some() || !self.rows.as_ref().is_some_and(|rows| rows.len() == self.count) { return Err(ValueError::invariant("ordered numeric cache is not ready").into()); }
        let demand = Self::publish_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = Some(self.rows.take()); self.published = true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.published)
    }

    /// 📏 Quotes one numeric element or the backing allocation return.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = self.rows.as_ref().filter(|rows| rows.is_empty()).map_or(0, |rows| rows.capacity() * size_of::<XlsxCellValue>());
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<XlsxCellValue>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// ♻️ Returns at most one element, allocation or empty owner on the original issuer.
    pub fn close(output: &mut Option<Self>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true) };
        if !cx.original_retirement_active() || !value.source(read, cx) { return Err(ValueError::invariant("ordered numeric rows retirement source changed").into()); }
        let demand = value.close_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let value = output.as_mut().expect("owner checked");
            match value.rows.as_mut() {
                Some(rows) if !rows.is_empty() => { rows.pop(); },
                Some(_) => { value.rows = None; },
                None => { *output = None; },
            }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}
