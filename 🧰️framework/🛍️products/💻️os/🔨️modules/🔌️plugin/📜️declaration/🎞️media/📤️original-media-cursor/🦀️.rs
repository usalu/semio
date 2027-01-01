//! 🧭 Bounded traversal of retained original media pages.
use super::{ArtifactIntrinsicMediaExportResult, ArtifactMediaExportResult};
use semio_framework_job::{OriginalCallerSourceLoan, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::RetainedCloneProgress};
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🧭 Borrows the actual result and Source loan for the lifetime of a page traversal.
pub struct OriginalMediaCursor<'a> {
    result: &'a ArtifactMediaExportResult,
    loan: &'a OriginalCallerSourceLoan,
    binding: OriginalSourceBinding,
    intrinsic: bool,
    page: usize,
    offset: usize,
    finished: bool,
}

impl<'a> OriginalMediaCursor<'a> {
    /// 📥 Binds the cursor to the original sealed result and caller loan.
    pub fn admit(result: &'a ArtifactMediaExportResult, loan: &'a OriginalCallerSourceLoan, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit_inner(result, loan, false, output, cx)
    }

    /// 🧬 Admits only the separately authored intrinsic-byte result.
    pub fn admit_intrinsic(result: &'a ArtifactIntrinsicMediaExportResult, loan: &'a OriginalCallerSourceLoan, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::admit_inner(&result.result, loan, true, output, cx)
    }

    fn admit_inner(result: &'a ArtifactMediaExportResult, loan: &'a OriginalCallerSourceLoan, intrinsic: bool, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        loan.validate_context(cx)?;
        if let Some(cursor) = output.as_ref() {
            if !cursor.binding.matches(cx) || !std::ptr::eq(cursor.result, result) || !std::ptr::eq(cursor.loan, loan) || cursor.intrinsic != intrinsic {
                return Err(ValueError::invariant("media cursor admission changed its original owners").into());
            }
            return Ok(true);
        }
        if !result.chunks.is_sealed() { return Err(ValueError::invariant("media cursor requires sealed output").into()); }
        let bytes = std::mem::size_of::<Self>();
        if cx.is_cancelled() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        *output = Some(Self { result, loan, binding: OriginalSourceBinding::borrow(cx), intrinsic, page: 0, offset: 0, finished: false });
        Ok(true)
    }

    /// 📖 Lends one page; the caller pays its own copy and accepts only after consuming the whole page.
    pub fn advance(&mut self, cx: &mut StepContext<'_>, accept: impl FnOnce(usize, &[u8], &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("media cursor requires its original Source").into()); }
        self.loan.validate_context(cx)?;
        if self.finished { return Ok(true); }
        let page_index = self.page;
        let offset = self.offset;
        let progress = self.result.chunks.with_original_page_at(page_index, cx, |page, total, cx| {
            let bytes = 2 * std::mem::size_of::<usize>() + std::mem::size_of::<bool>();
            if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            match page {
                None if offset == total => Ok(Some((page_index, offset, true))),
                None => Err(ValueError::invariant("media cursor reached an inconsistent extent").into()),
                Some(page) => {
                    let next = offset.checked_add(page.len()).filter(|next| !page.is_empty() && *next <= total).ok_or_else(|| ValueError::invariant("media cursor page exceeds its extent"))?;
                    let next_page = page_index.checked_add(1).ok_or_else(|| ValueError::invariant("media cursor page overflow"))?;
                    if accept(offset, page, cx)? { Ok(Some((next_page, next, false))) } else { Ok(None) }
                }
            }
        })?.flatten();
        if let Some((page, offset, finished)) = progress { self.page = page; self.offset = offset; self.finished = finished; }
        Ok(self.finished)
    }
}

/// 🧭 A paid page-owner lease and progress checkpoint that can live between Source turns.
pub struct OriginalMediaPageCheckpoint {
    binding: OriginalSourceBinding,
    pages: ControlledRetirement<super::ArtifactOutputChunks>,
    page: usize,
    offset: usize,
    total: usize,
    finished: bool,
    closing: bool,
}

impl OriginalMediaPageCheckpoint {
    /// 📥 Admits the exact sealed, undrained page owner under the original Source.
    pub fn admit(pages: &super::ArtifactOutputChunks, loan: &OriginalCallerSourceLoan, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        loan.validate_context(cx)?;
        if let Some(checkpoint) = output.as_ref() {
            if !checkpoint.binding.matches(cx) || checkpoint.closing || !checkpoint.pages.original().is_some_and(|owned| owned.same_operation(pages)) {
                return Err(ValueError::invariant("media page checkpoint changed its original owners").into());
            }
            return Ok(true);
        }
        if !pages.is_sealed() || pages.bytes_remaining() != pages.bytes() { return Err(ValueError::invariant("media page checkpoint requires undrained sealed output").into()); }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of::<super::ArtifactOutputChunks>();
        if cx.is_cancelled() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) || !cx.charge_work_unit() { return Ok(false); }
        let owned = ControlledRetirement::new(pages.clone()).map_err(|(error, _)| error)?;
        *output = Some(Self { binding: OriginalSourceBinding::borrow(cx), pages: owned, page: 0, offset: 0, total: pages.bytes(), finished: false, closing: false });
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        Ok(true)
    }

    /// 📖 Lends one page on each same-Source turn; only complete accepted pages advance.
    pub fn advance(&mut self, loan: &OriginalCallerSourceLoan, cx: &mut StepContext<'_>, accept: impl FnOnce(usize, &[u8], &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.closing { return Err(ValueError::invariant("media page checkpoint requires its original live Source").into()); }
        loan.validate_context(cx)?;
        if self.finished { return Ok(true); }
        let pages = self.pages.original().ok_or_else(|| ValueError::invariant("media page checkpoint is retiring"))?;
        let page_index = self.page;
        let offset = self.offset;
        let total = self.total;
        let progress = pages.with_original_page_at(page_index, cx, |page, observed, cx| {
            if observed != total { return Err(ValueError::invariant("media page checkpoint extent changed").into()); }
            let bytes = 2 * std::mem::size_of::<usize>() + std::mem::size_of::<bool>();
            if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            match page {
                None if offset == total => Ok(Some((page_index, offset, true))),
                None => Err(ValueError::invariant("media page checkpoint reached inconsistent EOF").into()),
                Some(page) => {
                    let next = offset.checked_add(page.len()).filter(|next| !page.is_empty() && *next <= total).ok_or_else(|| ValueError::invariant("media page checkpoint exceeds its extent"))?;
                    let next_page = page_index.checked_add(1).ok_or_else(|| ValueError::invariant("media page checkpoint overflow"))?;
                    if accept(offset, page, cx)? { Ok(Some((next_page, next, false))) } else { Ok(None) }
                }
            }
        })?.flatten();
        if let Some((page, offset, finished)) = progress { self.page = page; self.offset = offset; self.finished = finished; }
        Ok(self.finished)
    }

    /// 🛑 Begins controlled retirement while retaining the original page lease.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹 Retires at most one page-owner unit under the same retained Source.
    pub fn close_step(&mut self, loan: &OriginalCallerSourceLoan, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("media page checkpoint retirement requires its original Source").into()); }
        loan.validate_retirement_context(cx)?;
        if !self.closing { return Ok(false); }
        if self.pages.terminal_is_empty() { return Ok(true); }
        let demand = self.pages.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.pages.step(effect.grant().maximum_copy_bytes, effect))?;
        Ok(self.pages.terminal_is_empty())
    }

    /// ✅ Reports when the retained page lease is retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pages.terminal_is_empty() }
}

impl Drop for OriginalMediaPageCheckpoint {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "media page checkpoint requires controlled retirement"); }
}

/// 📦 A contiguous same-Source destination with explicit paid retirement.
pub struct OriginalMediaBuffer<'a> {
    result: &'a ArtifactMediaExportResult,
    loan: &'a OriginalCallerSourceLoan,
    binding: OriginalSourceBinding,
    bytes: Option<ControlledRetirement<Vec<u8>>>,
    intrinsic: bool,
    donated: bool,
    reserved: bool,
    failed: bool,
    finished: bool,
    closing: bool,
}

impl<'a> OriginalMediaBuffer<'a> {
    /// 📥 Admits the empty destination against the cursor's actual result and Source loan.
    pub fn admit(cursor: &OriginalMediaCursor<'a>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !cursor.binding.matches(cx) { return Err(ValueError::invariant("media buffer requires the cursor Source").into()); }
        cursor.loan.validate_context(cx)?;
        if let Some(buffer) = output.as_ref() {
            if !buffer.binding.matches(cx) || !std::ptr::eq(buffer.result, cursor.result) || !std::ptr::eq(buffer.loan, cursor.loan) || buffer.closing {
                return Err(ValueError::invariant("media buffer admission changed its original owners").into());
            }
            return Ok(true);
        }
        if cursor.page != 0 || cursor.offset != 0 || cursor.finished { return Err(ValueError::invariant("media buffer requires a fresh cursor").into()); }
        let bytes = std::mem::size_of::<Self>();
        if cx.is_cancelled() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        let owner = ControlledRetirement::new(Vec::new()).map_err(|(error, _)| error)?;
        *output = Some(Self { result: cursor.result, loan: cursor.loan, binding: OriginalSourceBinding::borrow(cx), bytes: Some(owner), intrinsic: cursor.intrinsic, donated: false, reserved: false, failed: false, finished: false, closing: false });
        Ok(true)
    }

    /// 📄 Copies one whole original page after reserving the exact destination under the Source grant.
    pub fn advance(&mut self, cursor: &mut OriginalMediaCursor<'a>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || !std::ptr::eq(self.result, cursor.result) || !std::ptr::eq(self.loan, cursor.loan) || self.intrinsic != cursor.intrinsic || self.closing || self.donated {
            return Err(ValueError::invariant("media buffer changed its original owners").into());
        }
        self.loan.validate_context(cx)?;
        if self.failed { return Err(ValueError::invariant("media buffer requires retirement after failure").into()); }
        if self.finished { return Ok(true); }
        if !self.reserved {
            let total = self.result.chunks.bytes();
            let demand = RetirementDemand { capacity_bytes: total, depth: 1, ..Default::default() };
            if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
            let buffer = self.bytes.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(|| ValueError::invariant("media buffer is retiring"))?;
            let allocated = buffer.try_reserve_exact(total);
            let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: buffer.capacity(), ..Default::default() };
            self.reserved = true;
            let receipt_refusal = cx.consume_retained(progress).err();
            self.failed = allocated.is_err() || receipt_refusal.is_some();
            return match (allocated, receipt_refusal) {
                (Ok(()), None) => Ok(false),
                (Err(_), receipt_refusal) => {
                    let failure = OriginalTurnFailure::from(ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "media buffer allocation failed").with_retained_progress(progress));
                    Err(OriginalTurnFailure { receipt_refusal, context_refusal: None, ..failure })
                }
                (Ok(()), Some(refusal)) => Err(refusal.into()),
            };
        }
        let buffer = self.bytes.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(|| ValueError::invariant("media buffer is retiring"))?;
        let done = cursor.advance(cx, |offset, page, cx| {
            if buffer.len() != offset || buffer.capacity() - buffer.len() < page.len() { return Err(ValueError::invariant("media buffer page changed extent").into()); }
            let demand = RetirementDemand { copy_bytes: page.len(), depth: 1, ..Default::default() };
            if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
            buffer.extend_from_slice(page);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: page.len(), ..Default::default() })?;
            Ok(true)
        });
        let done = match done { Ok(done) => done, Err(error) => { self.failed = true; return Err(error); } };
        if done {
            if buffer.len() != self.result.chunks.bytes() { return Err(ValueError::invariant("media buffer completed at a different extent").into()); }
            self.finished = true;
        }
        Ok(self.finished)
    }

    /// 📖 Borrows the completed exact output while the original Source remains live.
    pub fn with_complete<R>(&self, cx: &mut StepContext<'_>, read: impl FnOnce(&[u8]) -> R) -> Result<Option<R>, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.closing { return Err(ValueError::invariant("media buffer requires its original live Source").into()); }
        self.loan.validate_context(cx)?;
        if self.failed || !self.finished || cx.is_cancelled() || cx.should_yield() || !cx.charge_work_unit() { return Ok(None); }
        let bytes = self.bytes.as_ref().and_then(ControlledRetirement::original).ok_or_else(|| ValueError::invariant("media buffer is retiring"))?;
        Ok(Some(read(bytes)))
    }

    /// 📤 Moves the paid allocation into one exclusive same-Source recipient after exact EOF.
    pub fn donate(&mut self, output: &mut Option<OriginalMediaRecipient<'a>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("media donation requires its original Source").into()); }
        self.loan.validate_context(cx)?;
        if self.closing || self.donated || self.failed { return Err(ValueError::invariant("media buffer cannot donate again or after failure").into()); }
        if output.is_some() { return Err(ValueError::invariant("media recipient is occupied").into()); }
        if !self.finished { return Ok(false); }
        let owner = self.bytes.as_ref().ok_or_else(|| ValueError::invariant("media donation lost its owner"))?;
        let bytes = owner.original().ok_or_else(|| ValueError::invariant("media donation owner is retiring"))?;
        if bytes.len() != self.result.chunks.bytes() { return Err(ValueError::invariant("media donation changed its exact extent").into()); }
        let copy = std::mem::size_of::<OriginalMediaRecipient<'a>>() + std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();
        if cx.is_cancelled() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
        *output = Some(OriginalMediaRecipient { result: self.result, loan: self.loan, binding: OriginalSourceBinding::borrow(cx), bytes: self.bytes.take().unwrap(), schema: None, intrinsic: self.intrinsic, schema_ready: false, failed: false, emitted: false, closing: false });
        self.donated = true;
        Ok(true)
    }

    /// 🛑 Begins rollback or retirement of the complete destination.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹 Retires at most one unit under the same Source, preserving the owner on denial.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("media buffer retirement requires its original Source").into()); }
        self.loan.validate_retirement_context(cx)?;
        if !self.closing { return Ok(false); }
        let Some(owner) = self.bytes.as_mut() else { return Ok(true); };
        if owner.terminal_is_empty() { return Ok(true); }
        let demand = owner.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(effect.grant().maximum_copy_bytes, effect))?;
        Ok(owner.terminal_is_empty())
    }

    /// ✅ Reports when the destination's allocation is retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.bytes.as_ref().is_none_or(|owner| owner.terminal_is_empty()) }
}

impl Drop for OriginalMediaBuffer<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "media buffer requires controlled retirement"); }
}

/// 📬 Exclusive recipient of the already paid, complete media allocation.
pub struct OriginalMediaRecipient<'a> {
    result: &'a ArtifactMediaExportResult,
    loan: &'a OriginalCallerSourceLoan,
    binding: OriginalSourceBinding,
    bytes: ControlledRetirement<Vec<u8>>,
    schema: Option<ControlledRetirement<String>>,
    intrinsic: bool,
    schema_ready: bool,
    failed: bool,
    emitted: bool,
    closing: bool,
}

impl<'a> OriginalMediaRecipient<'a> {
    /// 📖 Lends the exact completed bytes and their original media metadata under the same Source.
    pub fn with_complete<R>(&self, cx: &mut StepContext<'_>, read: impl FnOnce(&ArtifactMediaExportResult, &[u8]) -> R) -> Result<Option<R>, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.closing || self.emitted || self.failed { return Err(ValueError::invariant("media recipient requires its original live Source").into()); }
        self.loan.validate_context(cx)?;
        if cx.is_cancelled() || cx.should_yield() || !cx.charge_work_unit() { return Ok(None); }
        let bytes = self.bytes.original().ok_or_else(|| ValueError::invariant("media recipient is retiring"))?;
        if bytes.len() != self.result.chunks.bytes() { return Err(ValueError::invariant("media recipient changed its exact extent").into()); }
        Ok(Some(read(self.result, bytes)))
    }

    /// 🧬 Emits the explicitly authored intrinsic bytes as one retained Media owner.
    pub fn emit_intrinsic(&mut self, output: &mut Option<OriginalIntrinsicMedia<'a>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("intrinsic media emission requires its original Source").into()); }
        self.loan.validate_context(cx)?;
        if !self.intrinsic || self.closing || self.failed || self.emitted { return Err(ValueError::invariant("intrinsic media emission requires an unused intrinsic result").into()); }
        if output.is_some() { return Err(ValueError::invariant("intrinsic media output is occupied").into()); }
        if !self.schema_ready {
            let text = self.result.schema.as_str();
            let metadata = std::mem::size_of::<Option<ControlledRetirement<String>>>();
            let demand = RetirementDemand { copy_bytes: text.len() + metadata, capacity_bytes: text.len(), depth: 1, ..Default::default() };
            if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
            if self.schema.is_none() {
                let schema = ControlledRetirement::new(String::new()).map_err(|(error, _)| error)?;
                self.schema = Some(schema);
            }
            let schema = self.schema.as_mut().and_then(ControlledRetirement::original_mut).ok_or_else(|| ValueError::invariant("intrinsic media schema is retiring"))?;
            let allocated = schema.try_reserve_exact(text.len());
            if allocated.is_ok() { schema.push_str(text); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: schema.len() + metadata, retained_capacity_bytes: schema.capacity(), ..Default::default() };
            let receipt_refusal = cx.consume_retained(progress).err();
            self.failed = allocated.is_err() || receipt_refusal.is_some();
            self.schema_ready = !self.failed;
            return match (allocated, receipt_refusal) {
                (Ok(()), None) => Ok(false),
                (Err(_), receipt_refusal) => {
                    let failure = OriginalTurnFailure::from(ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "intrinsic schema allocation failed").with_retained_progress(progress));
                    Err(OriginalTurnFailure { receipt_refusal, context_refusal: None, ..failure })
                }
                (Ok(()), Some(refusal)) => Err(refusal.into()),
            };
        }
        if !<semio_framework::Media as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() {
            return Err(ValueError::invariant("intrinsic media has no controlled retirement").into());
        }
        if !self.bytes.original_is_untouched() || !self.schema.as_ref().is_some_and(|schema| schema.original_is_untouched()) {
            return Err(ValueError::invariant("intrinsic media owners are no longer transferable").into());
        }
        let bytes = std::mem::size_of::<OriginalIntrinsicMedia<'a>>() + std::mem::size_of::<semio_framework::Media>();
        if cx.is_cancelled() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        let mut media = ControlledRetirement::<semio_framework::Media>::empty();
        let slot = media.original_slot_mut().ok_or_else(|| ValueError::invariant("intrinsic media destination is unavailable"))?;
        let schema = self.schema.as_mut().unwrap().take_original().unwrap();
        let value = self.bytes.take_original().unwrap();
        *slot = Some(semio_framework::Media { media_type: self.result.media_type, payload: semio_framework::MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(value) } });
        *output = Some(OriginalIntrinsicMedia { loan: self.loan, binding: OriginalSourceBinding::borrow(cx), media, closing: false });
        self.emitted = true;
        Ok(true)
    }

    /// 🛑 Starts retirement without releasing the paid allocation.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹 Retires at most one unit under the same Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("media recipient retirement requires its original Source").into()); }
        self.loan.validate_retirement_context(cx)?;
        if !self.closing { return Ok(false); }
        if let Some(schema) = self.schema.as_mut() {
            if !schema.terminal_is_empty() {
                let demand = schema.next_demand(cx.retained_grant().maximum_copy_bytes)?;
                if !cx.retained_work_can_enter(demand) { return Ok(false); }
                semio_framework_job::close_original_effect_step(cx, demand, |effect| schema.step(effect.grant().maximum_copy_bytes, effect))?;
                return Ok(false);
            }
        }
        if self.bytes.terminal_is_empty() { return Ok(true); }
        let demand = self.bytes.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.bytes.step(effect.grant().maximum_copy_bytes, effect))?;
        Ok(self.bytes.terminal_is_empty())
    }

    /// ✅ Reports when the allocation has retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.bytes.terminal_is_empty() && self.schema.as_ref().is_none_or(|schema| schema.terminal_is_empty()) }
}

impl Drop for OriginalMediaRecipient<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "media recipient requires controlled retirement"); }
}

/// 🎞️ A controlled actual intrinsic Media value bound to the original Source.
pub struct OriginalIntrinsicMedia<'a> {
    loan: &'a OriginalCallerSourceLoan,
    binding: OriginalSourceBinding,
    media: ControlledRetirement<semio_framework::Media>,
    closing: bool,
}

impl OriginalIntrinsicMedia<'_> {
    /// 📖 Lends the actual typed Media value to a paid same-Source consumer.
    pub fn with_media<R>(&self, cx: &mut StepContext<'_>, consume: impl FnOnce(&semio_framework::Media, &mut StepContext<'_>) -> Result<R, OriginalTurnFailure>) -> Result<Option<R>, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.closing { return Err(ValueError::invariant("intrinsic media consumer requires its original live Source").into()); }
        self.loan.validate_context(cx)?;
        if cx.is_cancelled() || cx.should_yield() || !cx.charge_work_unit() { return Ok(None); }
        let media = self.media.original().ok_or_else(|| ValueError::invariant("intrinsic media owner is retiring"))?;
        consume(media, cx).map(Some)
    }

    /// 🛑 Starts controlled retirement of the exact typed Media.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹 Retires at most one unit under the same Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("intrinsic media retirement requires its original Source").into()); }
        self.loan.validate_retirement_context(cx)?;
        if !self.closing { return Ok(false); }
        if self.media.terminal_is_empty() { return Ok(true); }
        let demand = self.media.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.media.step(effect.grant().maximum_copy_bytes, effect))?;
        Ok(self.media.terminal_is_empty())
    }

    /// ✅ Reports when the typed Media allocation has retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.media.terminal_is_empty() }
}

impl Drop for OriginalIntrinsicMedia<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "intrinsic media requires controlled retirement"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework::{MediaClass, MediaForm, MediaType};
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn paid_buffer_preserves_exact_pages_and_retires_partial_output() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        for case in cases.as_array().unwrap() {
            for cancel in [false, true] {
                let chunks = super::super::ArtifactOutputChunks::new(4096);
                for page in case["pages"].as_array().unwrap() {
                    chunks.push(page.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect()).unwrap();
                }
                chunks.seal().unwrap();
                let result = ArtifactMediaExportResult::structured(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, "fixture", "application/octet-stream", chunks).unwrap();
                let mut caller = OriginalJobFixtureCaller::admit(OperationId(16855), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
                let mut source = None;
                while source.is_none() { caller.turn(stock, |cx| cx.original_source_parent()?.admit_loan(&mut source, cx)).unwrap(); }
                let mut cursor = None;
                assert!(caller.turn(stock, |cx| OriginalMediaCursor::admit(&result, source.as_ref().unwrap(), &mut cursor, cx)).unwrap());
                let mut cursor = cursor.unwrap();
                let mut buffer = None;
                assert!(caller.turn(stock, |cx| OriginalMediaBuffer::admit(&cursor, &mut buffer, cx)).unwrap());
                let mut buffer = buffer.unwrap();
                let mut early = None;
                assert!(!caller.turn(stock, |cx| buffer.donate(&mut early, cx)).unwrap());
                assert!(early.is_none());
                let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..stock };
                if !case["bytes"].as_array().unwrap().is_empty() {
                    assert!(!caller.turn(denied, |cx| buffer.advance(&mut cursor, cx)).unwrap());
                    assert!(caller.turn(stock, |cx| buffer.with_complete(cx, |_| ())).unwrap().is_none());
                }
                if cancel {
                    caller.turn(stock, |cx| buffer.advance(&mut cursor, cx)).unwrap();
                    if !case["pages"].as_array().unwrap().is_empty() {
                        assert!(!caller.turn(stock, |cx| buffer.advance(&mut cursor, cx)).unwrap());
                        assert!(caller.turn(stock, |cx| buffer.with_complete(cx, |_| ())).unwrap().is_none());
                    }
                } else {
                    let mut done = false;
                    for _ in 0..16 {
                        if caller.turn(stock, |cx| buffer.advance(&mut cursor, cx)).unwrap() { done = true; break; }
                    }
                    assert!(done);
                    let expected: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
                    assert_eq!(caller.turn(stock, |cx| buffer.with_complete(cx, |actual| actual == expected)).unwrap(), Some(true));
                    let pointer = caller.turn(stock, |cx| buffer.with_complete(cx, |actual| actual.as_ptr() as usize)).unwrap().unwrap();
                    let mut recipient = None;
                    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
                    assert!(!caller.turn(denied, |cx| buffer.donate(&mut recipient, cx)).unwrap());
                    assert!(recipient.is_none());
                    assert_eq!(caller.turn(stock, |cx| buffer.with_complete(cx, |actual| actual.as_ptr() as usize)).unwrap(), Some(pointer));
                    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(16856), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
                    assert!(foreign.turn(stock, |cx| Ok(buffer.donate(&mut recipient, cx).is_err())).unwrap());
                    foreign.retire(stock);
                    assert!(recipient.is_none());
                    assert!(caller.turn(stock, |cx| buffer.donate(&mut recipient, cx)).unwrap());
                    let mut recipient = recipient.unwrap();
                    assert_eq!(caller.turn(stock, |cx| recipient.with_complete(cx, |metadata, actual| (metadata.schema.as_str() == "fixture" && actual == expected, actual.as_ptr() as usize))).unwrap(), Some((true, pointer)));
                    let mut wrong_mode = None;
                    assert!(caller.turn(stock, |cx| Ok(recipient.emit_intrinsic(&mut wrong_mode, cx).is_err())).unwrap());
                    assert!(wrong_mode.is_none());
                    let mut replay = None;
                    assert!(caller.turn(stock, |cx| Ok(buffer.donate(&mut replay, cx).is_err())).unwrap());
                    assert!(replay.is_none());
                    recipient.begin_close();
                    for _ in 0..1024 {
                        if recipient.terminal_is_empty() { break; }
                        caller.retirement_turn(stock, |cx| recipient.close_step(cx).map(|_| ())).unwrap();
                    }
                    assert!(recipient.terminal_is_empty());
                    drop(recipient);
                    assert_eq!(case["donation"]["denied"], "retained");
                    assert_eq!(case["donation"]["funded"], "moved");
                    assert_eq!(case["donation"]["replay"], "refused");
                }
                buffer.begin_close();
                for _ in 0..1024 {
                    if buffer.terminal_is_empty() { break; }
                    caller.retirement_turn(stock, |cx| buffer.close_step(cx).map(|_| ())).unwrap();
                }
                assert!(buffer.terminal_is_empty());
                drop(buffer);
                drop(cursor);
                let mut source = source.unwrap();
                for _ in 0..1024 {
                    if source.terminal_is_empty() { break; }
                    caller.retirement_turn(stock, |cx| source.close_step(cx.original_source_parent()?, cx).map(|_| ())).unwrap();
                }
                assert!(source.terminal_is_empty());
                drop(source);
                drop(result);
                caller.retire(stock);
            }
        }
    }

    #[test]
    fn typed_intrinsic_emission_moves_exact_paid_bytes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        for case in cases.as_array().unwrap() {
            let chunks = super::super::ArtifactOutputChunks::new(4096);
            for page in case["pages"].as_array().unwrap() {
                chunks.push(page.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect()).unwrap();
            }
            chunks.seal().unwrap();
            let result = ArtifactIntrinsicMediaExportResult::bytes(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, "block5d.catalog.geometry.bundle.v1", "application/zip", chunks).unwrap();
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(16857), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
            let mut loan = None;
            while loan.is_none() { caller.turn(stock, |cx| cx.original_source_parent()?.admit_loan(&mut loan, cx)).unwrap(); }
            let mut cursor = None;
            assert!(caller.turn(stock, |cx| OriginalMediaCursor::admit_intrinsic(&result, loan.as_ref().unwrap(), &mut cursor, cx)).unwrap());
            let mut cursor = cursor.unwrap();
            let mut buffer = None;
            assert!(caller.turn(stock, |cx| OriginalMediaBuffer::admit(&cursor, &mut buffer, cx)).unwrap());
            let mut buffer = buffer.unwrap();
            for _ in 0..16 { if caller.turn(stock, |cx| buffer.advance(&mut cursor, cx)).unwrap() { break; } }
            let pointer = caller.turn(stock, |cx| buffer.with_complete(cx, |bytes| bytes.as_ptr() as usize)).unwrap().unwrap();
            let mut recipient = None;
            assert!(caller.turn(stock, |cx| buffer.donate(&mut recipient, cx)).unwrap());
            let mut recipient = recipient.unwrap();
            let mut output = None;
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
            assert!(!caller.turn(denied, |cx| recipient.emit_intrinsic(&mut output, cx)).unwrap());
            assert!(output.is_none());
            assert_eq!(caller.turn(stock, |cx| recipient.with_complete(cx, |_, bytes| bytes.as_ptr() as usize)).unwrap(), Some(pointer));
            let mut foreign = OriginalJobFixtureCaller::admit(OperationId(16858), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
            assert!(foreign.turn(stock, |cx| Ok(recipient.emit_intrinsic(&mut output, cx).is_err())).unwrap());
            foreign.retire(stock);
            assert!(!caller.turn(stock, |cx| recipient.emit_intrinsic(&mut output, cx)).unwrap());
            assert!(!caller.turn(denied, |cx| recipient.emit_intrinsic(&mut output, cx)).unwrap());
            assert!(output.is_none());
            assert_eq!(caller.turn(stock, |cx| recipient.with_complete(cx, |_, bytes| bytes.as_ptr() as usize)).unwrap(), Some(pointer));
            for _ in 0..16 { if caller.turn(stock, |cx| recipient.emit_intrinsic(&mut output, cx)).unwrap() { break; } }
            let mut output = output.expect("paid intrinsic media");
            let expected: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
            assert_eq!(case["media"]["mode"], "intrinsicBytes");
            let expected_schema = case["media"]["schema"].as_str().unwrap();
            let checked = caller.turn(stock, |cx| output.with_media(cx, |media, _| {
                let semio_framework::MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(bytes) } = &media.payload else { panic!("intrinsic bytes"); };
                Ok(schema == expected_schema && bytes == &expected && bytes.as_ptr() as usize == pointer)
            })).unwrap();
            assert_eq!(checked, Some(true));
            assert!(caller.turn(stock, |cx| Ok(output.with_media::<()>(cx, |_, _| Err(ValueError::invariant("fixture sink refusal").into())).is_err())).unwrap());
            assert_eq!(caller.turn(stock, |cx| output.with_media(cx, |media, _| {
                let semio_framework::MediaPayload::Intrinsic { value: semio_framework_value::DslValue::Bytes(bytes), .. } = &media.payload else { panic!("intrinsic bytes"); };
                Ok(bytes.as_ptr() as usize)
            })).unwrap(), Some(pointer));
            let mut replay = None;
            assert!(caller.turn(stock, |cx| Ok(recipient.emit_intrinsic(&mut replay, cx).is_err())).unwrap());
            output.begin_close();
            for _ in 0..1024 { if output.terminal_is_empty() { break; } caller.retirement_turn(stock, |cx| output.close_step(cx).map(|_| ())).unwrap(); }
            assert!(output.terminal_is_empty()); drop(output);
            recipient.begin_close();
            for _ in 0..1024 { if recipient.terminal_is_empty() { break; } caller.retirement_turn(stock, |cx| recipient.close_step(cx).map(|_| ())).unwrap(); }
            assert!(recipient.terminal_is_empty()); drop(recipient);
            buffer.begin_close();
            for _ in 0..1024 { if buffer.terminal_is_empty() { break; } caller.retirement_turn(stock, |cx| buffer.close_step(cx).map(|_| ())).unwrap(); }
            assert!(buffer.terminal_is_empty()); drop(buffer);
            drop(cursor);
            let mut loan = loan.unwrap();
            for _ in 0..1024 { if loan.terminal_is_empty() { break; } caller.retirement_turn(stock, |cx| loan.close_step(cx.original_source_parent()?, cx).map(|_| ())).unwrap(); }
            assert!(loan.terminal_is_empty()); drop(loan);
            drop(result); caller.retire(stock);
        }
    }

    #[test]
    fn exact_pages_retry_and_foreign_source_are_bounded() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        for case in cases.as_array().unwrap() {
            let chunks = super::super::ArtifactOutputChunks::new(4096);
            for page in case["pages"].as_array().unwrap() {
                let bytes: Vec<u8> = page.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
                chunks.push(bytes).unwrap();
            }
            chunks.seal().unwrap();
            let result = ArtifactMediaExportResult::structured(MediaType { class: MediaClass::Kit, form: MediaForm::Type }, "fixture", "application/octet-stream", chunks).unwrap();
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(16853), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
            let mut source = None;
            while source.is_none() { caller.turn(stock, |cx| cx.original_source_parent()?.admit_loan(&mut source, cx)).unwrap(); }
            let mut cursor = None;
            assert!(caller.turn(stock, |cx| OriginalMediaCursor::admit(&result, source.as_ref().unwrap(), &mut cursor, cx)).unwrap());
            let mut cursor = cursor.unwrap();
            let mut foreign = OriginalJobFixtureCaller::admit(OperationId(16854), Generation(1), stock, || Some(1), u64::MAX, 1 << 24);
            assert!(foreign.turn(stock, |cx| Ok(cursor.advance(cx, |_, _, _| Ok(true)).is_err())).unwrap());
            foreign.retire(stock);
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
            assert!(!caller.turn(denied, |cx| cursor.advance(cx, |_, _, _| panic!("unpaid read"))).unwrap());
            if !case["pages"].as_array().unwrap().is_empty() {
                let mut first = None;
                assert!(!caller.turn(stock, |cx| cursor.advance(cx, |offset, page, _| {
                    first = Some((offset, page.len()));
                    Ok(false)
                })).unwrap());
                assert_eq!(first, Some((0, case["pages"][0].as_array().unwrap().len())));
            }
            let mut actual = Vec::new();
            for _ in 0..16 {
                if caller.turn(stock, |cx| cursor.advance(cx, |offset, page, cx| {
                    assert_eq!(offset, actual.len());
                    let bytes = page.len();
                    if cx.retained_grant().maximum_copy_bytes < bytes { return Ok(false); }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    actual.extend_from_slice(page);
                    Ok(true)
                })).unwrap() { break; }
            }
            let expected: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
            assert_eq!(actual, expected);
            drop(cursor);
            let mut source = source.unwrap();
            for _ in 0..1024 {
                if source.terminal_is_empty() { break; }
                caller.retirement_turn(stock, |cx| source.close_step(cx.original_source_parent()?, cx).map(|_| ())).unwrap();
            }
            assert!(source.terminal_is_empty());
            drop(source);
            drop(result);
            caller.retire(stock);
        }
    }
}
