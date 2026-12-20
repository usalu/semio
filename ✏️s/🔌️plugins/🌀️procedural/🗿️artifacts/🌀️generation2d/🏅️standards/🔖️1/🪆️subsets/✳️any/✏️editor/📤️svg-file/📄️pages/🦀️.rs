//! 📄️ The original SVG page and its transfer to the one download of the retained command.

use semio_framework_value::{retained_clone::RetainedCloneClose, OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::__job::{close_original_effect_step, InteractiveJobCloseStep, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_plugin::{MediaClass, MediaConstruction, MediaForm, MediaType};

pub const FORMAT_ID: &str = "svg";
pub const KIND: &str = "s.stdio.svg@1.1";
pub const MIME: &str = "image/svg+xml";
pub const FILENAME: &str = "drawing.svg";
pub const MEDIA: MediaType = MediaType { class: MediaClass::TwoD, form: MediaForm::Vector };
pub const MAXIMUM_BYTES: usize = 8_192;

#[derive(Default, semio_framework_value::RetireOwned)]
struct Pages {
    page: Option<Vec<u8>>,
}

/// 🧱️ One bounded page that the document writer fills and the download finally takes whole.
pub struct SvgPages {
    pages: Option<Pages>,
    retire: RetainedCloneClose,
    construction: MediaConstruction,
}

impl Default for SvgPages {
    fn default() -> Self {
        Self { pages: Some(Pages::default()), retire: Default::default(), construction: Default::default() }
    }
}

impl SvgPages {
    /// 📌️ Whether the writer has filled the whole page.
    pub fn full(&self) -> bool {
        self.pages.as_ref().and_then(|pages| pages.page.as_ref()).is_some_and(|page| page.len() == MAXIMUM_BYTES)
    }

    /// 🧾️ Advances one admitted page birth, writer emission, or whole-page transfer.
    pub fn advance(
        &mut self,
        finished: bool,
        cx: &mut StepContext<'_>,
        emit: impl FnOnce(&mut Vec<u8>, usize, &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, OriginalRetirementFailure>,
    ) -> Result<Option<String>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let pages = self.pages.as_mut().ok_or_else(|| ValueError::invariant("SVG publication lost its page owner"))?;
        if pages.page.is_none() || !self.construction.terminal_is_empty() {
            let copy = size_of::<Vec<u8>>();
            self.construction.built(cx, &mut pages.page, birth(copy, MAXIMUM_BYTES), || {
                let mut page = Vec::new();
                page.try_reserve_exact(MAXIMUM_BYTES).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "SVG output page allocation refused"))?;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: page.capacity(), ..Default::default() };
                Ok((page, progress))
            })?;
            return Ok(None);
        }
        if finished {
            let copy = size_of::<Vec<u8>>();
            if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(None); }
            let bytes = pages.page.take().ok_or_else(|| ValueError::invariant("SVG publication lost its written page"))?;
            cx.consume_work(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            return String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "SVG writer produced invalid UTF-8").into());
        }
        let page = pages.page.as_mut().ok_or_else(|| ValueError::invariant("SVG publication lost its writable page"))?;
        let initial = page.len();
        if initial > MAXIMUM_BYTES { return Err(ValueError::invariant("SVG page exceeds its document limit").into()); }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| emit(page, MAXIMUM_BYTES, effect))? else {
            return Ok(None);
        };
        cx.consume_work(work);
        let receipt = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(receipt)?;
        if !(initial..=MAXIMUM_BYTES).contains(&page.len()) || receipt.copied_bytes < page.len() - initial {
            return Err(ValueError::invariant("SVG writer exceeded its original page or copy receipt").into());
        }
        Ok(None)
    }

    /// 📏️ Quotes the selected construction or page-state close event.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.construction.terminal_is_empty() {
            self.construction.close_demand(body)
        } else {
            self.retire.next_owner_demands::<Pages>(self.pages.is_some(), &None, body)
        }
    }

    /// ♻️ Returns the page allocation through its original close authority.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(progress) = self.construction.close_step(cx)? {
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.retire.is_empty() { return self.retire.step_granted(body, effect); }
            let turn = self.retire.begin_granted(&mut self.pages, effect);
            semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.pages.is_none() && self.retire.is_empty() && self.construction.terminal_is_empty()
    }
}

impl Drop for SvgPages {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "SVG publication requires its original paid close");
    }
}

fn birth(copy_bytes: usize, capacity_bytes: usize) -> OriginalConstructionDemand {
    OriginalConstructionDemand { items: 1, copy_bytes, capacity_bytes, release_bytes: 0, depth: 1 }
}
