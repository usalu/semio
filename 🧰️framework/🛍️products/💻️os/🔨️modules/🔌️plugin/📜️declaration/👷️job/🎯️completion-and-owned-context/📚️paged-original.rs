//! 📚️ Drives a scoped Original host read into funded reusable pages.
use super::{DocumentOriginalReadAuthority, DocumentOriginalReadSession};
use semio_framework::kernel::document_original::DOCUMENT_ORIGINAL_PAGE_BYTES;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_plugin_decl_media::original_media::document_collector::DocumentOriginalPagedCollector;
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Stage {
    Open,
    Request,
    Read,
    Return,
    Close,
}

/// 📦️ Retains the exact host session until the bounded source is complete and reconciled.
pub struct DocumentOriginalPagedRead<const N: usize> {
    session: DocumentOriginalReadSession,
    pages: Option<DocumentOriginalPagedCollector<N>>,
    stage: Stage,
}

impl<const N: usize> DocumentOriginalPagedRead<N> {
    /// 📏️ Quotes the scoped host session and enclosing paged cursor.
    pub fn begin_demand() -> RetirementDemand {
        Self::with_move(DocumentOriginalReadSession::begin_demand(), size_of::<Self>())
    }

    /// 🎟️ Opens a paged read using the initiating Store-qualified source.
    pub fn begin(authority: &DocumentOriginalReadAuthority, link: &str, hash: [u8; 32], cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        if !Self::can_step(cx, Self::begin_demand(), 2) { return Ok(None); }
        let Some(session) = DocumentOriginalReadSession::begin(authority, link, hash, cx)? else { return Ok(None) };
        Self::record_move(cx, size_of::<Self>())?;
        Ok(Some(Self { session, pages: None, stage: Stage::Open }))
    }

    /// 📐️ Quotes only the next admission, page read, transfer, or closure.
    pub fn demand(&self, authority: &DocumentOriginalReadAuthority, link: &str, body: usize) -> Result<RetirementDemand, ValueError> {
        if !matches!(self.stage, Stage::Close) { self.session.check_scope(authority, link)?; }
        match self.stage {
            Stage::Open if self.session.length().is_none() => self.session.demand(authority, link, body),
            Stage::Open => Ok(Self::with_move(Self::stage_demand(), size_of::<Option<DocumentOriginalPagedCollector<N>>>())),
            Stage::Request if self.pages()?.is_complete() => Ok(Self::stage_demand()),
            Stage::Request => Ok(Self::with_move(DocumentOriginalReadSession::page_request_demand(), size_of::<Stage>())),
            Stage::Read => {
                if let Some((offset, page)) = self.session.page() {
                    let pages = self.pages()?;
                    if pages.accepted_bytes() == offset + page.len() { return Ok(Self::stage_demand()); }
                    return pages.demand(offset, page);
                }
                self.session.demand(authority, link, body)
            }
            Stage::Return => Ok(Self::with_move(self.session.page_retirement_demand(body)?, size_of::<Stage>())),
            Stage::Close => self.session.close_demand(body),
        }
    }

    /// 🧵️ Performs one paid source transition and leaves any asynchronous receipt with its session.
    pub fn advance(&mut self, authority: &DocumentOriginalReadAuthority, link: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.session.validate(cx)?;
        if !authority.matches_work(cx) { return Err(ValueError::invariant("paged Original authority changed").into()); }
        let demand = self.demand(authority, link, cx.retained_grant().maximum_copy_bytes)?;
        if !Self::can_step(cx, demand, 2) { return Ok(()); }
        match self.stage {
            Stage::Open => {
                let Some(length) = self.session.length() else { return self.session.advance(authority, link, cx) };
                let pages = DocumentOriginalPagedCollector::new(length, N, DOCUMENT_ORIGINAL_PAGE_BYTES as usize)?;
                Self::record_move(cx, demand.copy_bytes)?;
                self.pages = Some(pages);
                self.stage = Stage::Request;
            }
            Stage::Request => {
                let pages = self.pages()?;
                if pages.is_complete() {
                    Self::record_move(cx, size_of::<Stage>())?;
                    self.session.begin_close();
                    self.stage = Stage::Close;
                } else if self.session.request_page(pages.accepted_bytes(), cx)? {
                    Self::record_move(cx, size_of::<Stage>())?;
                    self.stage = Stage::Read;
                }
            }
            Stage::Read => {
                let Some((offset, page)) = self.session.page() else { return self.session.advance(authority, link, cx) };
                let pages = self.pages.as_mut().ok_or_else(|| ValueError::invariant("paged Original receiver is absent"))?;
                if pages.accepted_bytes() == offset + page.len() {
                    Self::record_move(cx, size_of::<Stage>())?;
                    self.stage = Stage::Return;
                } else if let Some((outcome, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| pages.append(offset, page, effect))? {
                    cx.consume_work(work);
                    match outcome {
                        Ok(receipt) => cx.consume_retained(receipt)?,
                        Err(error) => {
                            cx.consume_retained(error.retained_progress())?;
                            return Err(error.into());
                        }
                    }
                }
            }
            Stage::Return => {
                if self.session.retire_page(cx)? {
                    Self::record_move(cx, size_of::<Stage>())?;
                    self.stage = Stage::Request;
                }
            }
            Stage::Close => { self.session.close_step(cx)?; }
        }
        Ok(())
    }

    /// ✅️ The full source owner is ready only after its exact remote cleanup proof.
    pub fn is_ready(&self) -> bool {
        matches!(self.stage, Stage::Close) && self.session.terminal_is_empty() && self.pages.as_ref().is_some_and(DocumentOriginalPagedCollector::is_complete)
    }

    /// 📏️ Quotes the funded paged source transfer without copying encoded bytes.
    pub fn take_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PagedBytes<N>>>>(), depth: 1, ..Default::default() }
    }

    /// 🎁️ Transfers the complete immutable source after its host session has retired.
    pub fn take(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ControlledRetirement<PagedBytes<N>>>, OriginalTurnFailure> {
        self.session.validate(cx)?;
        if !self.is_ready() { return Err(ValueError::invariant("paged Original is incomplete or its host still owns it").into()); }
        if !Self::can_step(cx, Self::take_demand(), 1) { return Ok(None); }
        let pages = self.pages.as_mut().ok_or_else(|| ValueError::invariant("paged Original receiver is absent"))?;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| pages.take(effect))? else { return Ok(None) };
        cx.consume_work(work);
        let Some((source, receipt)) = result? else { return Ok(None) };
        cx.consume_retained(receipt)?;
        Ok(Some(source))
    }

    /// 📏️ Quotes cleanup of the host session before local page return.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.session.terminal_is_empty() { return self.session.close_demand(body); }
        self.pages.as_ref().map_or(Ok(Default::default()), |pages| pages.close_demand(body))
    }

    /// 🧹️ Retires the exact request and then returns each paid page.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.session.validate(cx)?;
        if !self.session.terminal_is_empty() {
            self.session.begin_close();
            self.session.close_step(cx)?;
            return Ok(false);
        }
        if let Some(pages) = self.pages.as_mut().filter(|pages| !pages.terminal_is_empty()) {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = pages.close_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| pages.close_step(body, effect).expect("live paged Original owner"))?;
        }
        Ok(self.terminal_is_empty())
    }

    /// ✅️ Reports the host session and original page backing have both returned.
    pub fn terminal_is_empty(&self) -> bool {
        self.session.terminal_is_empty() && self.pages.as_ref().is_none_or(DocumentOriginalPagedCollector::terminal_is_empty)
    }

    fn pages(&self) -> Result<&DocumentOriginalPagedCollector<N>, ValueError> {
        self.pages.as_ref().ok_or_else(|| ValueError::invariant("paged Original receiver is absent"))
    }

    fn stage_demand() -> RetirementDemand { Self::with_move(Default::default(), size_of::<Stage>()) }

    fn with_move(mut demand: RetirementDemand, bytes: usize) -> RetirementDemand {
        demand.copy_bytes = demand.copy_bytes.saturating_add(bytes);
        demand.depth = demand.depth.max(1);
        demand
    }

    fn can_step(cx: &StepContext<'_>, demand: RetirementDemand, items: usize) -> bool {
        !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() >= items as u64
            && cx.retained_grant().maximum_items >= items && cx.retained_work_can_enter(demand)
    }

    fn record_move(cx: &mut StepContext<'_>, bytes: usize) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(())
    }
}
