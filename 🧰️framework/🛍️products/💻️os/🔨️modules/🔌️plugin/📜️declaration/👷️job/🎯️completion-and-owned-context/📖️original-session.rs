//! 📡️ Retains one operation-bound document Original read and its exact host receipts.

use semio_framework::{
    kernel::document_original::{DocumentOriginalPageHeader, DocumentOriginalReceipt, DOCUMENT_ORIGINAL_PAGE_BYTES},
    Fault,
};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_plugin_actor_host::{requests::{OriginalOpenIdentity, SharedRequestReceiver}, RetainedOriginalHost};
use std::mem::size_of;

use super::{DocumentOriginalReadAuthority, DocumentOriginalReadWake};
use semio_framework_job::OriginalSourceBinding;
use semio_framework_value::ValueRefusalKind;

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OriginalStep {
    Open,
    Pull { offset: usize, length: u32 },
    Close,
    Abandon,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct OriginalDescriptor {
    pub owner: u64,
    pub length: usize,
    pub hash: [u8; 32],
}

struct OriginalPage {
    pub header: DocumentOriginalPageHeader,
    frame: Vec<u8>,
}

enum OriginalAnswer {
    Pending { owner: u64 },
    Opened(OriginalDescriptor),
    Page(OriginalPage),
    Closed,
    Reconciled,
    Retry,
}

struct OriginalRound {
    step: OriginalStep,
    receiver: Option<SharedRequestReceiver>,
    reply: Option<Result<Vec<u8>, Fault>>,
    started: bool,
    retiring_reply: Option<ControlledRetirement<Result<Vec<u8>, Fault>>>,
}

impl OriginalRound {
    pub fn new(step: OriginalStep) -> Self {
        Self { step, receiver: None, reply: None, started: false, retiring_reply: None }
    }

    pub fn step(&self) -> OriginalStep {
        self.step
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.receiver.is_none() && self.reply.is_none() && self.retiring_reply.is_none()
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiver) = self.receiver.as_ref() {
            if receiver.terminal_is_empty() {
                return Ok(fixed(size_of::<Option<SharedRequestReceiver>>()));
            }
            return receiver.close_demands(body);
        }
        if let Some(retiring) = self.retiring_reply.as_ref() {
            if retiring.terminal_is_empty() {
                return Ok(fixed(size_of::<Option<ControlledRetirement<Result<Vec<u8>, Fault>>>>()));
            }
            return retiring.next_demand(body);
        }
        if self.reply.is_some() {
            return Ok(fixed(size_of::<Option<Result<Vec<u8>, Fault>>>() + size_of::<Option<ControlledRetirement<Result<Vec<u8>, Fault>>>>()));
        }
        Ok(RetirementDemand::default())
    }

    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if !cx.retained_work_can_enter(demand) || cx.retirement_should_yield() {
            return Ok(());
        }
        if let Some(receiver) = self.receiver.as_mut() {
            if receiver.terminal_is_empty() {
                self.receiver = None;
                return spend(cx, demand, 0, 0);
            }
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = receiver.close_step(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
        } else if let Some(retiring) = self.retiring_reply.as_mut() {
            if retiring.terminal_is_empty() {
                self.retiring_reply = None;
                return spend(cx, demand, 0, 0);
            }
            semio_framework_job::close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?;
        } else if let Some(reply) = self.reply.take() {
            self.retiring_reply = Some(ControlledRetirement::retain(reply));
            return spend(cx, demand, 0, 0);
        }
        Ok(())
    }

    pub fn collect_for_close(&mut self, cx: &mut StepContext<'_>) -> Result<Option<u64>, OriginalTurnFailure> {
        if self.reply.is_none() {
            if let Some(receiver) = self.receiver.as_mut() {
                self.reply = receiver.take_original(cx)?;
            }
        }
        let Some(Ok(frame)) = self.reply.as_ref() else {
            return Ok(None);
        };
        if !matches!(frame.first().copied(), Some(0 | 1)) {
            return Ok(None);
        }
        Ok(match DocumentOriginalReceipt::decode(frame) {
            Some(DocumentOriginalReceipt::Pending { owner, .. } | DocumentOriginalReceipt::Opened { owner, .. }) if owner != 0 => Some(owner),
            _ => None,
        })
    }

    pub fn waiting(&self) -> bool {
        self.reply.is_none() && self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending)
    }

    pub fn demand(&self, document: &str, link: &str, owner: Option<u64>, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiver) = self.receiver.as_ref() {
            if receiver.terminal_is_empty() {
                return Ok(RetirementDemand { copy_bytes: size_of::<Option<SharedRequestReceiver>>(), depth: 1, ..Default::default() });
            }
            if self.reply.is_none() {
                return Ok(RetirementDemand { copy_bytes: size_of::<Option<Result<Vec<u8>, Fault>>>(), depth: 1, ..Default::default() });
            }
            return receiver.close_demands(body);
        }
        if let Some(reply) = self.reply.as_ref() {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<OriginalAnswer>() + size_of::<Option<Result<Vec<u8>, Fault>>>(),
                release_bytes: reply.as_ref().ok().filter(|frame| !matches!(self.step, OriginalStep::Pull { .. }) || frame.first() != Some(&2)).map_or(0, Vec::capacity),
                depth: 1,
                ..Default::default()
            });
        }
        let strings = if self.step == OriginalStep::Open && owner.is_none() { document.len() + link.len() + 32 } else { 0 };
        Ok(RetirementDemand { copy_bytes: size_of::<Option<SharedRequestReceiver>>() + strings, capacity_bytes: SharedRequestReceiver::admission_capacity_bytes() + strings, depth: 1, ..Default::default() })
    }

    pub fn advance(&mut self, host: &RetainedOriginalHost, document: &str, link: &str, hash: [u8; 32], owner: Option<u64>, open_identity: Option<OriginalOpenIdentity>, poll: bool, wake: &DocumentOriginalReadWake, cx: &mut StepContext<'_>) -> Result<Option<OriginalAnswer>, OriginalTurnFailure> {
        let demand = self.demand(document, link, owner, cx.retained_grant().maximum_copy_bytes)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        if let Some(receiver) = self.receiver.as_mut() {
            if receiver.terminal_is_empty() {
                self.receiver = None;
                spend(cx, demand, 0, 0)?;
            } else if self.reply.is_none() {
                self.reply = receiver.take_original(cx)?;
                if self.reply.is_none() && receiver.is_disconnected() {
                    return Err(invalid("original host reply disconnected").into());
                }
            } else {
                let grant = cx.retained_grant();
                let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| receiver.close_step(effect))? else {
                    return Ok(None);
                };
                cx.consume_work(work);
                let result = result?;
                cx.consume_retained(result.progress())?;
            }
            return Ok(None);
        }
        if let Some(reply) = self.reply.as_ref() {
            let frame = reply.as_ref().map_err(|_| invalid("original host request failed"))?;
            let answer = match accepted(self.step, owner, hash, open_identity, frame)? {
                ReceiptHeader::Page(header) => {
                    let Some(Ok(frame)) = self.reply.take() else {
                        unreachable!();
                    };
                    return spend(cx, demand, 0, 0).map(|()| Some(OriginalAnswer::Page(OriginalPage { header, frame })));
                }
                ReceiptHeader::Answer(answer) => answer,
            };
            let released = frame.capacity();
            self.reply = None;
            spend(cx, demand, 0, released)?;
            return Ok(Some(answer));
        }
        if self.started {
            return Err(invalid("original host round already settled").into());
        }
        let wake = wake.waker();
        let receiver = match (self.step, owner, poll) {
            (OriginalStep::Open, None, false) => host.original_open_retained(document.to_owned(), link.to_owned(), hash, wake),
            (OriginalStep::Abandon, None, false) => host.original_abandon_retained(&open_identity.ok_or_else(||invalid("original abandon lost its issued open"))?, wake),
            (_, Some(owner), true) | (OriginalStep::Open, Some(owner), false) => host.original_poll_retained(owner, wake),
            (OriginalStep::Pull { offset, length, .. }, Some(owner), false) => host.original_read_retained(owner, offset as u64, length, wake),
            (OriginalStep::Close, Some(owner), false) => host.original_close_retained(owner, wake),
            _ => return Err(invalid("original host request has no owner").into()),
        }
        .map_err(|_| invalid("original host refused the request"))?;
        self.receiver = Some(receiver);
        self.started = true;
        spend(cx, demand, demand.capacity_bytes, 0)?;
        Ok(None)
    }
}

enum ReceiptHeader {
    Answer(OriginalAnswer),
    Page(DocumentOriginalPageHeader),
}

fn accepted(step: OriginalStep, expected_owner: Option<u64>, expected_hash: [u8; 32], open_identity: Option<OriginalOpenIdentity>, frame: &[u8]) -> Result<ReceiptHeader, ValueError> {
    if frame.first() == Some(&2) {
        let (header, _) = DocumentOriginalPageHeader::decode(frame).ok_or_else(|| invalid("original host page is malformed"))?;
        let OriginalStep::Pull { offset, length, .. } = step else {
            return Err(invalid("unexpected original host page"));
        };
        if expected_owner != Some(header.owner) || header.offset != offset as u64 || header.length != length as usize {
            return Err(invalid("original host page changed its owner or extent"));
        }
        return Ok(ReceiptHeader::Page(header));
    }
    let receipt = DocumentOriginalReceipt::decode(frame).ok_or_else(|| invalid("original host receipt is malformed"))?;
    let answer = match (step, receipt) {
        (_, DocumentOriginalReceipt::Pending { owner, .. }) if owner != 0 && expected_owner.is_none_or(|expected| expected == owner) => OriginalAnswer::Pending { owner },
        (OriginalStep::Open, DocumentOriginalReceipt::Opened { owner, length, hash }) if owner != 0 && expected_owner.is_none_or(|expected| expected == owner) && hash == expected_hash => {
            let length = usize::try_from(length).ok().filter(|length| *length <= u32::MAX as usize).ok_or_else(|| invalid("original host source exceeds extent"))?;
            OriginalAnswer::Opened(OriginalDescriptor { owner, length, hash })
        }
        (OriginalStep::Close, DocumentOriginalReceipt::Closed { owner }) if expected_owner == Some(owner) => OriginalAnswer::Closed,
        (OriginalStep::Abandon, DocumentOriginalReceipt::Reconciled { open_req }) if open_identity.is_some_and(|identity|identity.matches_receipt(open_req)) => OriginalAnswer::Reconciled,
        (OriginalStep::Abandon, DocumentOriginalReceipt::Failure { .. }) => OriginalAnswer::Retry,
        (OriginalStep::Open, DocumentOriginalReceipt::Missing { .. }) => return Err(invalid("the committed original link is unavailable")),
        (_, DocumentOriginalReceipt::Failure { .. }) => return Err(invalid("original host refused the selected source")),
        _ => return Err(invalid("original host receipt changed its owner or request")),
    };
    Ok(ReceiptHeader::Answer(answer))
}

fn page_length(total: usize, offset: usize) -> Result<u32, ValueError> {
    total.checked_sub(offset).filter(|extent| *extent != 0).map(|extent| extent.min(DOCUMENT_ORIGINAL_PAGE_BYTES) as u32).ok_or_else(|| invalid("original read exceeds its committed extent"))
}

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand, capacity: usize, release: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, released_bytes: release })?;
    cx.consume_fuel(1);
    Ok(())
}

/// 📖️ An operation-bound Original session owns every request receiver and its private remote owner.
pub struct DocumentOriginalReadSession {
    binding: OriginalSourceBinding,
    host: ControlledRetirement<RetainedOriginalHost>,
    wake: ControlledRetirement<DocumentOriginalReadWake>,
    link_address: usize,
    link_length: usize,
    document_address: usize,
    document_length: usize,
    hash: [u8; 32],
    owner: Option<u64>,
    reconcile: Option<OriginalOpenIdentity>,
    length: Option<usize>,
    round: Option<OriginalRound>,
    poll: bool,
    page: Option<OriginalPage>,
    retiring_page: Option<ControlledRetirement<Vec<u8>>>,
    closing: bool,
    closed: bool,
}

impl DocumentOriginalReadSession {
    /// 📏️ Quotes the fixed session and its retained host alias before opening.
    pub fn begin_demand() -> RetirementDemand {
        fixed(2 * size_of::<Self>() + size_of::<OriginalRound>())
    }

    /// 🎟️ Binds a session to a Store-qualified link and the initiating Original source.
    pub fn begin(authority: &DocumentOriginalReadAuthority, link: &str, hash: [u8; 32], cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        if !authority.matches_work(cx) {
            return Err(invalid("original read authority belongs to another operation").into());
        }
        if link.is_empty() || link.len() > 256 || authority.document().is_empty() || authority.document().len() > 256 {
            return Err(invalid("original read scope is invalid").into());
        }
        let wake = authority.wake().ok_or_else(|| invalid("original read has no mounted wake"))?;
        let demand = Self::begin_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let document = authority.document();
        let session = Self {
            binding: OriginalSourceBinding::borrow(cx),
            host: ControlledRetirement::retain(authority.host().alias()),
            wake: ControlledRetirement::retain(wake.alias()),
            link_address: link.as_ptr() as usize,
            link_length: link.len(),
            document_address: document.as_ptr() as usize,
            document_length: document.len(),
            hash,
            owner: None,
            reconcile: None,
            length: None,
            round: Some(OriginalRound::new(OriginalStep::Open)),
            poll: false,
            page: None,
            retiring_page: None,
            closing: false,
            closed: false,
        };
        spend(cx, demand, 0, 0)?;
        Ok(Some(session))
    }

    pub(super) fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.binding.matches(cx) {
            return Err(invalid("original read operation changed"));
        }
        Ok(())
    }

    /// 📏️ Quotes the next open, verification, page or close request turn.
    pub fn demand(&self, authority: &DocumentOriginalReadAuthority, link: &str, body: usize) -> Result<RetirementDemand, ValueError> {
        self.check_scope(authority, link)?;
        match self.round.as_ref() {
            Some(round) => add_transition(round.demand(authority.document(), link, self.owner, body)?),
            None => Ok(fixed(size_of::<Option<OriginalRound>>())),
        }
    }

    pub(super) fn check_scope(&self, authority: &DocumentOriginalReadAuthority, link: &str) -> Result<(), ValueError> {
        let document = authority.document();
        if (link.as_ptr() as usize, link.len()) != (self.link_address, self.link_length)
            || (document.as_ptr() as usize, document.len()) != (self.document_address, self.document_length)
            || self.host.original().is_none_or(|host| host.instance_id() != authority.host().instance_id())
        {
            return Err(invalid("original read scope changed"));
        }
        Ok(())
    }

    /// 📥️ Advances only the currently owned host request; no owner token is exposed.
    pub fn advance(&mut self, authority: &DocumentOriginalReadAuthority, link: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate(cx)?;
        if !authority.matches_work(cx) {
            return Err(invalid("original read authority belongs to another operation").into());
        }
        self.check_scope(authority, link)?;
        if self.closing || self.closed || cx.is_cancelled() {
            return Err(invalid("original read is closing").into());
        }
        let wake = self.wake.original().ok_or_else(|| invalid("original wake retired"))?;
        let Some(round) = self.round.as_mut() else {
            return Ok(());
        };
        if round.step() == OriginalStep::Open && self.reconcile.is_none() && round.receiver.is_some() {
            let identity=round.receiver.as_ref().and_then(SharedRequestReceiver::original_open_identity).ok_or_else(||invalid("original open lost its issued identity"))?;
            let demand=fixed(size_of::<Option<OriginalOpenIdentity>>());
            if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
            self.reconcile=Some(identity); spend(cx,demand,0,0)?; return Ok(());
        }
        if round.step() == OriginalStep::Open && self.owner.is_none() && round.receiver.is_some() && round.reply.is_none() {
            if let Some(owner) = round.collect_for_close(cx)? {
                self.owner = Some(owner);
            }
            if round.reply.is_some() {
                return Ok(());
            }
            if round.waiting() {
                if let Some(receiver) = round.receiver.as_ref() {
                    wake.park_while_pending(receiver);
                }
                return Ok(());
            }
        }
        let metadata = transition_demand();
        if cx.should_yield() || cx.fuel_remaining() < 2 || cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(metadata) {
            return Ok(());
        }
        spend(cx, metadata, 0, 0)?;
        let step = round.step();
        let host = self.host.original().ok_or_else(|| invalid("original host retired"))?;
        let Some(answer) = round.advance(host, authority.document(), link, self.hash, self.owner, self.reconcile, self.poll, wake, cx)? else {
            if let Some(receiver) = round.receiver.as_ref().filter(|receiver| receiver.is_pending()) {
                wake.park_while_pending(receiver);
            }
            return Ok(());
        };
        self.round = None;
        match answer {
            OriginalAnswer::Pending { owner, .. } => {
                self.owner = Some(owner);
                self.poll = true;
                self.round = Some(OriginalRound::new(step));
            }
            OriginalAnswer::Opened(descriptor) => {
                self.owner = Some(descriptor.owner);
                self.length = Some(descriptor.length);
                self.poll = false;
            }
            OriginalAnswer::Page(page) => {
                self.page = Some(page);
                self.poll = false;
            }
            OriginalAnswer::Closed | OriginalAnswer::Reconciled | OriginalAnswer::Retry => return Err(invalid("original read closed unexpectedly").into()),
        }
        Ok(())
    }

    /// 📐️ Returns the verified remote source length after its opening receipt.
    pub fn length(&self) -> Option<usize> {
        self.length
    }

    /// 📄️ Borrows the exact currently owned page without transferring its allocation.
    pub fn page(&self) -> Option<(usize, &[u8])> {
        let page = self.page.as_ref()?;
        let offset = usize::try_from(page.header.offset).ok()?;
        Some((offset, page.frame.get(page.frame.len().checked_sub(page.header.length)?..)?))
    }

    pub(super) fn page_request_demand() -> RetirementDemand {
        fixed(size_of::<Option<OriginalRound>>())
    }

    pub(super) fn page_retirement_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(page) = self.retiring_page.as_ref() {
            return if page.terminal_is_empty() { Ok(fixed(size_of::<Option<ControlledRetirement<Vec<u8>>>>())) } else { page.next_demand(body) };
        }
        Ok(if self.page.is_some() { fixed(size_of::<Option<OriginalPage>>() + size_of::<Option<ControlledRetirement<Vec<u8>>>>()) } else { Default::default() })
    }

    /// 📬️ Schedules one bounded page only after the previous page has retired.
    pub fn request_page(&mut self, offset: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.closed || self.owner.is_none() || self.length.is_none() || self.round.is_some() || self.page.is_some() || self.retiring_page.is_some() {
            return Err(invalid("original page request is not ready").into());
        }
        let demand = Self::page_request_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let length = page_length(self.length.unwrap(), offset)?;
        self.round = Some(OriginalRound::new(OriginalStep::Pull { offset, length }));
        spend(cx, demand, 0, 0)?;
        Ok(true)
    }

    /// ♻️ Requests paid release of the current page before another page is read.
    pub fn retire_page(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.retiring_page.is_none() {
            let Some(_) = self.page.as_ref() else {
                return Ok(true);
            };
            let demand = fixed(size_of::<Option<OriginalPage>>() + size_of::<Option<ControlledRetirement<Vec<u8>>>>());
            if cx.retirement_should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            self.retiring_page = Some(ControlledRetirement::retain(self.page.take().unwrap().frame));
            spend(cx, demand, 0, 0)?;
            return Ok(false);
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let retiring = self.retiring_page.as_mut().unwrap();
        if retiring.terminal_is_empty() {
            let demand = fixed(size_of::<Option<ControlledRetirement<Vec<u8>>>>());
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            self.retiring_page = None;
            spend(cx, demand, 0, 0)?;
            return Ok(true);
        }
        let demand = retiring.next_demand(body)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?;
        Ok(false)
    }

    /// 🛑️ Begins cancellation without abandoning an in-flight opening receiver.
    pub fn begin_close(&mut self) {
        self.closing = true;
    }
    /// 📏️ Quotes the next cancellation or retirement turn.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.page.is_some() || self.retiring_page.is_some() {
            return self.page_retirement_demand(body);
        }
        if let Some(round) = self.round.as_ref() {
            if round.step() == OriginalStep::Abandon && round.started && (round.reply.as_ref().is_some_and(Result::is_err) || (round.reply.is_none() && round.receiver.as_ref().is_none_or(SharedRequestReceiver::is_disconnected))) {
                return if round.terminal_is_empty() { Ok(fixed(size_of::<Option<OriginalRound>>())) } else { round.close_demand(body) };
            }
            if round.step() == OriginalStep::Open && self.reconcile.is_none() && round.receiver.is_some() {
                return Ok(fixed(size_of::<Option<OriginalOpenIdentity>>()));
            }
            if matches!(round.step(), OriginalStep::Close | OriginalStep::Abandon) {
                return add_transition(round.demand("", "", self.owner, body)?);
            }
            if round.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending) && round.reply.is_none() {
                return Ok(RetainedOriginalHost::cancel_original_receiver_demand());
            }
            if round.receiver.is_some() && round.reply.is_none() {
                return Ok(fixed(size_of::<Option<Result<Vec<u8>, Fault>>>()));
            }
            if !round.terminal_is_empty() {
                return round.close_demand(body);
            }
            return Ok(fixed(size_of::<Option<OriginalRound>>()));
        }
        if original_close_needs_abandon(self.owner, self.reconcile.is_some(), self.closed)? { return Ok(fixed(size_of::<Option<OriginalRound>>() + size_of::<Option<u64>>() + size_of::<bool>())); }
        if !self.host.terminal_is_empty() {
            return self.host.next_demand(body);
        }
        if !self.wake.terminal_is_empty() {
            return self.wake.next_demand(body);
        }
        Ok(Default::default())
    }

    /// ♻️ Returns the pending receiver, closes its remote owner and retires local custody.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        self.closing = true;
        if self.page.is_some() || self.retiring_page.is_some() {
            self.retire_page(cx)?;
            return Ok(false);
        }
        if let Some(round) = self.round.as_mut() {
            if round.step() == OriginalStep::Open && self.reconcile.is_none() && round.receiver.is_some() {
                let identity=round.receiver.as_ref().and_then(SharedRequestReceiver::original_open_identity).ok_or_else(||invalid("original open lost its issued identity"))?;
                let demand=fixed(size_of::<Option<OriginalOpenIdentity>>());
                if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
                self.reconcile=Some(identity); spend(cx,demand,0,0)?; return Ok(false);
            }
            if round.step() == OriginalStep::Abandon && round.started && (round.reply.as_ref().is_some_and(Result::is_err) || (round.reply.is_none() && round.receiver.as_ref().is_none_or(SharedRequestReceiver::is_disconnected))) {
                if !round.terminal_is_empty() { round.close(cx)?; return Ok(false); }
                let demand = fixed(size_of::<Option<OriginalRound>>());
                if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
                self.round = None; spend(cx, demand, 0, 0)?; return Ok(false);
            }
            if matches!(round.step(), OriginalStep::Close | OriginalStep::Abandon) {
                let metadata = transition_demand();
                if cx.retirement_should_yield() || cx.fuel_remaining() < 2 || cx.retained_grant().maximum_items < 2 || !cx.retained_work_can_enter(metadata) {
                    return Ok(false);
                }
                spend(cx, metadata, 0, 0)?;
                let host = self.host.original().ok_or_else(|| invalid("original host retired before close"))?;
                let wake = self.wake.original().ok_or_else(|| invalid("original wake retired before close"))?;
                let Some(answer) = round.advance(host, "", "", self.hash, self.owner, self.reconcile, self.poll, wake, cx)? else {
                    if !cx.original_retirement_active() {
                        if let Some(receiver) = round.receiver.as_ref().filter(|receiver| receiver.is_pending()) {
                            wake.park_while_pending(receiver);
                        }
                    }
                    return Ok(false);
                };
                let abandoning = round.step() == OriginalStep::Abandon;
                self.round = None;
                match answer {
                    OriginalAnswer::Pending { owner, .. } if !abandoning => {
                        self.owner = Some(owner);
                        self.poll = true;
                        self.round = Some(OriginalRound::new(OriginalStep::Close));
                    }
                    OriginalAnswer::Pending { .. } | OriginalAnswer::Retry if abandoning => {}
                    OriginalAnswer::Reconciled if abandoning => { self.reconcile = None; self.closed = true; }
                    OriginalAnswer::Closed => {
                        self.owner = None;
                        self.reconcile = None;
                        self.closed = true;
                        self.poll = false;
                    }
                    _ => return Err(invalid("original close returned an unexpected receipt").into()),
                }
                return Ok(false);
            }
            if round.receiver.is_some() && round.reply.is_none() {
                if let Some(owner) = round.collect_for_close(cx)? {
                    if self.owner.is_some_and(|expected| expected != owner) {
                        return Err(invalid("original close receipt changed owner").into());
                    }
                    self.owner = Some(owner);
                }
                if round.reply.is_none() && round.waiting() {
                    if cx.original_retirement_active() {
                        let host=self.host.original().ok_or_else(||invalid("original host retired before receiver cancellation"))?;
                        let wake=self.wake.original().ok_or_else(||invalid("original wake retired before receiver cancellation"))?.waker();
                        let demand=RetainedOriginalHost::cancel_original_receiver_demand();
                        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
                        let receiver=round.receiver.as_mut().unwrap();
                        semio_framework_job::close_original_effect_step(cx,demand,|effect| {
                            let result=host.cancel_original_receiver(receiver,&wake,effect);
                            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work:effect.performed_work() })
                        })?;
                    }
                    return Ok(false);
                }
                if round.reply.is_none() && self.owner.is_none() && self.reconcile.is_none() {
                    let identity = round.receiver.as_ref().and_then(SharedRequestReceiver::original_open_identity).ok_or_else(||invalid("disconnected original open lost its issued identity"))?;
                    let demand = fixed(size_of::<Option<OriginalOpenIdentity>>());
                    if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
                    self.reconcile = Some(identity); spend(cx, demand, 0, 0)?; return Ok(false);
                }
            }
            if round.step() == OriginalStep::Open && self.owner.is_none() {
                if let Some(reply) = round.reply.as_ref() {
                    if !open_reply_can_retire(self.owner, self.reconcile.is_some(), reply) {
                        return Err(invalid("original open ended without a closable owner").into());
                    }
                }
            }
            if !round.terminal_is_empty() {
                round.close(cx)?;
                return Ok(false);
            }
            let demand = fixed(size_of::<Option<OriginalRound>>());
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            self.round = None;
            spend(cx, demand, 0, 0)?;
            return Ok(false);
        }
        if original_close_needs_abandon(self.owner, self.reconcile.is_some(), self.closed)? {
            let demand = fixed(size_of::<Option<OriginalRound>>() + size_of::<Option<u64>>() + size_of::<bool>());
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
            self.owner = None; self.poll = false; self.round = Some(OriginalRound::new(OriginalStep::Abandon)); spend(cx, demand, 0, 0)?; return Ok(false);
        }
        self.closed = true;
        if !self.host.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.host.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.host.step(body, effect))?;
            return Ok(false);
        }
        if !self.wake.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.wake.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.wake.step(body, effect))?;
        }
        Ok(self.terminal_is_empty())
    }

    /// ✅️ Reports completion only after remote close and paid local retirement.
    pub fn terminal_is_empty(&self) -> bool {
        self.closed && self.reconcile.is_none() && self.round.is_none() && self.page.is_none() && self.retiring_page.is_none() && self.host.terminal_is_empty() && self.wake.terminal_is_empty()
    }
}

fn original_close_needs_abandon(owner: Option<u64>, has_open_identity: bool, closed: bool) -> Result<bool, ValueError> {
    if has_open_identity && !closed { return Ok(true); }
    if owner.is_some() || has_open_identity { return Err(invalid("original close lost its issued open identity")); }
    Ok(false)
}

fn open_reply_can_retire(owner: Option<u64>, has_open_identity: bool, reply: &Result<Vec<u8>, Fault>) -> bool {
    has_open_identity || owner.is_some() || reply.as_ref().ok().and_then(|frame| DocumentOriginalReceipt::decode(frame)).is_some_and(|receipt| matches!(receipt, DocumentOriginalReceipt::Missing { .. }))
}

fn transition_demand() -> RetirementDemand {
    fixed(size_of::<Option<OriginalRound>>() + size_of::<Option<OriginalPage>>() + size_of::<Option<usize>>() + size_of::<Option<u64>>() + size_of::<Option<OriginalOpenIdentity>>() + size_of::<bool>())
}

fn add_transition(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> {
    demand.copy_bytes = demand.copy_bytes.checked_add(transition_demand().copy_bytes).ok_or_else(|| invalid("original read quote overflow"))?;
    Ok(demand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disconnected_open_keeps_exact_scope_and_never_treats_revocation_as_cleanup() {
        use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
        use semio_plugin_actor_host::{Host, requests::{RequestRegistry, RequestCloseStep}};
        use std::task::Waker;
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(1), u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let registry = RequestRegistry::new();
        let host = Host::new(registry.for_instance(9)).retained_original_host();
        let mut receiver = host.original_open_retained("doc".into(), "picker".into(), [1;32], Waker::noop().clone()).unwrap();
        let identity = receiver.original_open_identity().unwrap();
        let semio_framework::kernel::Effect::DocumentOriginalOpen { req, .. } = registry.drain().pop().unwrap() else { panic!("open effect") };
        let good = DocumentOriginalReceipt::Reconciled { open_req:req.0 }.encode().unwrap();
        let wrong = DocumentOriginalReceipt::Reconciled { open_req:req.0 + 1 }.encode().unwrap();
        assert!(accepted(OriginalStep::Abandon, None, [1;32], Some(identity), &good).is_ok());
        assert!(accepted(OriginalStep::Abandon, None, [1;32], Some(identity), &wrong).is_err());
        let foreign = RequestRegistry::new();
        let other = Host::new(foreign.for_instance(9)).retained_original_host();
        assert!(other.original_abandon_retained(&identity,Waker::noop().clone()).is_err());
        let mut close = registry.begin_cancel_instance(9);
        assert!(host.original_open_retained("doc".into(),"other".into(),[1;32],Waker::noop().clone()).is_err());
        assert!(Host::new(registry.for_instance(9)).retained_original_host().original_open_retained("doc".into(),"other".into(),[1;32],Waker::noop().clone()).is_err());
        let mut cleanup=host.original_abandon_retained(&identity,Waker::noop().clone()).unwrap();
        let semio_framework::kernel::Effect::DocumentOriginalAbandon { req:cleanup_req,open_req }=registry.drain().pop().unwrap() else { panic!("cleanup effect") };
        assert_eq!(open_req.0,req.0);
        let mut receipt=Some(Ok(good));
        if let Some(wake)=registry.accept_document_original(semio_framework::kernel::RequestId(cleanup_req.0),&mut receipt).unwrap(){wake.wake();}
        registry.release_document_original(semio_framework::kernel::RequestId(cleanup_req.0));
        for _ in 0..64 {
            if cleanup.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| { let demand=cleanup.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_source_effect_step(cx,demand,|effect| { let result=cleanup.close_step(effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work:effect.performed_work() }) })?; Ok(()) }).unwrap();
        }
        assert!(cleanup.terminal_is_empty());
        while registry.cancel_instance_step(&mut close) != RequestCloseStep::Complete {}
        assert!(receiver.is_disconnected());
        assert!(host.original_abandon_retained(&identity,Waker::noop().clone()).is_err());
        for _ in 0..64 {
            if receiver.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| { let demand=receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?; semio_framework_job::close_original_source_effect_step(cx,demand,|effect| { let result=receiver.close_step(effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work:effect.performed_work() }) })?; Ok(()) }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        caller.retire(grant);
    }

    #[test]
    fn cancellation_keeps_open_fifo_and_retires_partial_only_for_exact_wake() {
        use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
        use semio_plugin_actor_host::{Host, requests::{RequestRegistry, RequestCloseStep}};
        use std::{sync::Arc,task::{Wake,Waker}};
        struct Signal; impl Wake for Signal { fn wake(self:Arc<Self>) {} }
        let grant=semio_framework_value::RetainedCloneGrant { maximum_items:64,maximum_copy_bytes:65_536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64 };
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(92),Generation(1),grant,||Some(1),u64::MAX,1<<20);
        caller.retain_dispatch().unwrap();
        let registry=RequestRegistry::new();
        let host=Host::new(registry.for_instance(9)).retained_original_host();
        let wake=Waker::from(Arc::new(Signal)); let foreign=Waker::from(Arc::new(Signal));
        let mut receiver=host.original_open_retained("doc".into(),"picker".into(),[1;32],wake.clone()).unwrap();
        let open=receiver.original_open_identity().unwrap();
        let effects=registry.drain();
        let semio_framework::kernel::Effect::DocumentOriginalOpen{req,..}=&effects[0] else { panic!("open effect") };
        registry.append_chunk(*req,&[1,2,3],false,1024).unwrap();
        for candidate in [&foreign,&wake] {
            caller.retirement_turn(grant,|cx| { let demand=RetainedOriginalHost::cancel_original_receiver_demand(); semio_framework_job::close_original_source_effect_step(cx,demand,|effect| { let result=host.cancel_original_receiver(&mut receiver,candidate,effect); RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()}) })?; Ok(()) }).unwrap();
            if candidate.will_wake(&foreign) { assert!(receiver.is_pending()); }
        }
        assert!(receiver.is_disconnected());
        let mut late=Some(Ok(vec![7]));
        assert!(registry.accept_document_original(*req,&mut late).ok().flatten().is_none());
        assert!(late.is_some());
        let mut cleanup=host.original_abandon_retained(&open,wake.clone()).unwrap();
        caller.retirement_turn(grant,|cx| { let demand=RetainedOriginalHost::cancel_original_receiver_demand(); semio_framework_job::close_original_source_effect_step(cx,demand,|effect| { let result=host.cancel_original_receiver(&mut cleanup,&wake,effect); RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()}) })?; Ok(()) }).unwrap();
        assert!(cleanup.is_pending());
        let first = registry.drain();
        let [semio_framework::kernel::Effect::DocumentOriginalAbandon { req: first_cleanup, open_req: first_open }] = first.as_slice() else { panic!("first open reconciliation") };
        let mut queued=host.original_open_retained("doc".into(),"queued".into(),[1;32],wake.clone()).unwrap();
        let queued_open=queued.original_open_identity().unwrap();
        caller.retirement_turn(grant,|cx| { let demand=RetainedOriginalHost::cancel_original_receiver_demand(); semio_framework_job::close_original_source_effect_step(cx,demand,|effect| { let result=host.cancel_original_receiver(&mut queued,&wake,effect); RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()}) })?; Ok(()) }).unwrap();
        assert!(queued.is_disconnected());
        let mut queued_cleanup=host.original_abandon_retained(&queued_open,wake.clone()).unwrap();
        let second = registry.drain();
        let [semio_framework::kernel::Effect::DocumentOriginalOpen { .. }, semio_framework::kernel::Effect::DocumentOriginalAbandon { req: second_cleanup, open_req: second_open }] = second.as_slice() else { panic!("queued open precedes its reconciliation") };
        let mut cursor=registry.begin_cancel_instance(9);
        for _ in 0..=semio_plugin_actor_host::requests::REQUEST_SLOTS {
            assert_eq!(registry.cancel_instance_step(&mut cursor), RequestCloseStep::Pending);
        }
        for (request, open) in [(first_cleanup, first_open), (second_cleanup, second_open)] {
            let id = semio_framework::kernel::RequestId(request.0);
            let mut receipt = Some(Ok(DocumentOriginalReceipt::Reconciled { open_req: open.0 }.encode().unwrap()));
            assert!(registry.resolve_document_original(id, &mut receipt).is_ok());
            registry.release_document_original(id);
        }
        assert_eq!(registry.cancel_instance_step(&mut cursor), RequestCloseStep::Complete);
        for target in [&mut receiver,&mut cleanup,&mut queued,&mut queued_cleanup] {
            let mut closer = OriginalJobFixtureCaller::admit(OperationId(92), Generation(1), grant, || Some(1), u64::MAX, 1 << 20);
            closer.retain_dispatch().unwrap();
            for _ in 0..64 { if target.terminal_is_empty(){break} closer.retirement_turn(grant,|cx| { let demand=target.close_demands(cx.retained_grant().maximum_copy_bytes)?; eprintln!("[TRACE-RX] demand={demand:?} pending={} disconnected={}", target.is_pending(), target.is_disconnected()); semio_framework_job::close_original_source_effect_step(cx,demand,|effect| {let result=target.close_step(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})})?;Ok(()) }).unwrap(); }
            assert!(target.terminal_is_empty());
            closer.retire(grant);
        }
        caller.retire(grant);
    }

    #[test]
    fn close_requires_the_issued_open_identity() {
        let law: serde_json::Value = serde_json::from_str(include_str!("original-session.json")).unwrap();
        for row in law["closeTransitions"].as_array().unwrap() {
            let owner = row["owner"].as_bool().unwrap().then_some(7);
            let actual = original_close_needs_abandon(owner, row["hasOpenIdentity"].as_bool().unwrap(), row["closed"].as_bool().unwrap());
            match row["action"].as_str().unwrap() {
                "abandon" => assert_eq!(actual.unwrap(), true),
                "retire" => assert_eq!(actual.unwrap(), false),
                "refuse" => assert!(actual.is_err()),
                _ => panic!("unknown close action"),
            }
        }
    }

    #[test]
    fn open_close_never_invents_a_returned_owner() {
        let law: serde_json::Value = serde_json::from_str(include_str!("original-session.json")).unwrap();
        for row in law["openClose"].as_array().unwrap() {
            let bytes = match row["kind"].as_str().unwrap() {
                "missing" => DocumentOriginalReceipt::Missing { link_known: true }.encode().unwrap(),
                "failure" => DocumentOriginalReceipt::Failure { code: semio_framework::kernel::document_original::DocumentOriginalFailure::Unavailable }.encode().unwrap(),
                "malformed" => vec![255],
                _ => panic!("unknown fixture reply"),
            };
            let owner = row["owner"].as_bool().unwrap().then_some(7);
            let has_open_identity = row["hasOpenIdentity"].as_bool().unwrap_or(false);
            assert_eq!(open_reply_can_retire(owner, has_open_identity, &Ok(bytes)), row["canRetire"].as_bool().unwrap());
        }
    }

    #[test]
    fn receipts_keep_private_owner_hash_and_extent_bound() {
        let law: serde_json::Value = serde_json::from_str(include_str!("original-session.json")).unwrap();
        for row in law["cases"].as_array().unwrap() {
            let expected = [3; 32];
            let owner = row["owner"].as_u64();
            let received = row["receiptOwner"].as_u64().unwrap();
            let step = match row["step"].as_str().unwrap() {
                "open" => OriginalStep::Open,
                "pull" => OriginalStep::Pull { offset: row["offset"].as_u64().unwrap() as usize, length: 3 },
                "close" => OriginalStep::Close,
                _ => panic!("unknown source step"),
            };
            let receipt = match row["receipt"].as_str().unwrap() {
                "opened" => DocumentOriginalReceipt::Opened { owner: received, length: 3, hash: if row["hashMatches"].as_bool().unwrap() { expected } else { [4; 32] } },
                "pending" => DocumentOriginalReceipt::Pending { owner: received, verified: 0, total: 0 },
                "page" => DocumentOriginalReceipt::Page { owner: received, offset: row["pageOffset"].as_u64().unwrap(), bytes: vec![1, 2, 3] },
                "closed" => DocumentOriginalReceipt::Closed { owner: received },
                _ => panic!("unknown source receipt"),
            };
            assert_eq!(accepted(step, owner, expected, None, &receipt.encode().unwrap()).is_ok(), row["valid"].as_bool().unwrap());
        }
    }
}
