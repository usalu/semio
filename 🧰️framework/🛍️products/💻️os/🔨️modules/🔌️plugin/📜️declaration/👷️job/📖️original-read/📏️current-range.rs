//! 📏️ Reads bounded ranges of a byte file from the exact mounted document revision.
use std::mem::size_of;

use semio_framework::Fault;
use semio_framework_job::{close_original_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_replication_mutation::parse_byte_file_url;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_plugin_actor_host::{requests::SharedRequestReceiver, CurrentByteRangeRequest, RetainedOriginalHost};

use super::{DocumentOriginalReadAuthority, DocumentOriginalReadWake};

/// 📐️ A current document byte read can return at most one byte-tree chunk.
pub const DOCUMENT_CURRENT_BYTE_PAGE_BYTES: usize = CurrentByteRangeRequest::MAXIMUM_BYTES as usize;
const URL_BYTES: usize = 96;
type Reply = Result<Vec<u8>, Fault>;

fn page_extent_valid(size: usize, offset: usize, length: usize) -> bool {
    (1..=DOCUMENT_CURRENT_BYTE_PAGE_BYTES).contains(&length) &&
        offset.checked_add(length).is_some_and(|end| end <= size)
}

fn exact_reply_size(requested: usize, returned: usize) -> bool { requested == returned }

fn fixed(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}

fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand, capacity: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

#[derive(Clone, Copy)]
struct Range { offset: usize, length: usize }

/// 🛂️ One mounted command's authority over a retained byte file, with one owned range at a time.
pub struct DocumentCurrentByteReadSession {
    binding: OriginalSourceBinding,
    host: ControlledRetirement<RetainedOriginalHost>,
    wake: ControlledRetirement<DocumentOriginalReadWake>,
    operation: u64,
    generation: u64,
    revision: [u8; 32],
    url: [u8; URL_BYTES],
    url_length: usize,
    file_length: usize,
    range: Option<Range>,
    receiver: Option<SharedRequestReceiver>,
    reply: Option<Reply>,
    retiring_reply: Option<ControlledRetirement<Reply>>,
    closing: bool,
}

impl DocumentCurrentByteReadSession {
    /// 📏️ Quotes the fixed session and its retained host and wake aliases.
    pub fn begin_demand() -> RetirementDemand { fixed(2 * size_of::<Self>()) }

    /// 📏️ Resolves the canonical file extent without acquiring any host ownership.
    pub fn declared_length(url: &str) -> Option<usize> {
        (url.len() <= URL_BYTES).then(|| parse_byte_file_url(url)).flatten()
            .and_then(|reference| usize::try_from(reference.byte_size).ok())
    }

    /// 🎟️ Binds a canonical byte-file URL to the issuing operation and revision.
    pub fn begin(authority: &DocumentOriginalReadAuthority, url: &str, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        Self::begin_with_copy(authority, url, cx, 0)
    }

    /// 📐️ Quotes source admission and fixed bookkeeping in the destination frame.
    pub fn begin_with_copy_demand(copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        let mut demand = Self::begin_demand();
        demand.copy_bytes = demand.copy_bytes.checked_add(copy_bytes).ok_or_else(|| ValueError::invariant("current byte source destination quote overflow"))?;
        Ok(demand)
    }

    /// 🎟️ Binds the exact source and charges a caller's additional fixed bookkeeping.
    pub fn begin_with_copy(authority: &DocumentOriginalReadAuthority, url: &str, cx: &mut StepContext<'_>, copy_bytes: usize) -> Result<Option<Self>, OriginalTurnFailure> {
        if !authority.matches_work(cx) {
            return Err(ValueError::invariant("current byte read authority belongs to another operation").into());
        }
        let length = Self::declared_length(url).ok_or_else(|| ValueError::invariant("current byte read URL is invalid"))?;
        let wake = authority.wake().ok_or_else(|| ValueError::invariant("current byte read has no mounted wake"))?;
        let demand = Self::begin_with_copy_demand(copy_bytes)?;
        if cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let mut stored_url = [0; URL_BYTES];
        stored_url[..url.len()].copy_from_slice(url.as_bytes());
        let (operation, generation, revision) = authority.current_range_coordinates();
        let session = Self {
            binding: OriginalSourceBinding::borrow(cx),
            host: ControlledRetirement::retain(authority.host().alias()),
            wake: ControlledRetirement::retain(wake.alias()),
            operation, generation, revision, url: stored_url, url_length: url.len(), file_length: length,
            range: None, receiver: None, reply: None, retiring_reply: None, closing: false,
        };
        spend(cx, demand, 0)?;
        Ok(Some(session))
    }

    /// 📏️ The exact file length declared by the canonical URL.
    pub fn length(&self) -> usize { self.file_length }

    /// 🛂️ Checks that this turn still belongs to the receipt's initiating Source.
    pub fn validate_source(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.binding.matches(cx) { return Err(ValueError::invariant("current byte read changed original Source")); }
        Ok(())
    }

    /// 📐️ Quotes storing the next page extent.
    pub fn request_demand() -> RetirementDemand { fixed(size_of::<Option<Range>>()) }

    /// 📬️ Schedules a single positive, in-bounds page after previous custody has retired.
    pub fn request_page(&mut self, offset: usize, length: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_source(cx)?;
        if self.closing || self.range.is_some() {
            return Err(ValueError::invariant("current byte read is closing or has a page").into());
        }
        if !page_extent_valid(self.file_length, offset, length) {
            return Err(ValueError::invariant("current byte page extent is invalid").into());
        }
        let demand = Self::request_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        self.range = Some(Range { offset, length });
        spend(cx, demand, 0)?;
        Ok(true)
    }

    fn send_demand(&self) -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<SharedRequestReceiver>>() + size_of::<CurrentByteRangeRequest>() + self.url_length,
            capacity_bytes: SharedRequestReceiver::admission_capacity_bytes() + self.url_length,
            depth: 1,
            ..Default::default()
        }
    }

    fn receiver_demand(receiver: &SharedRequestReceiver, body: usize) -> Result<RetirementDemand, ValueError> {
        if receiver.terminal_is_empty() { Ok(fixed(size_of::<Option<SharedRequestReceiver>>())) }
        else { receiver.close_demands(body) }
    }

    /// 📏️ Quotes issue, receipt admission or receipt retirement, as appropriate.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiver) = self.receiver.as_ref() {
            return if self.reply.is_none() { Ok(fixed(size_of::<Option<Reply>>())) } else { Self::receiver_demand(receiver, body) };
        }
        if self.reply.is_some() || self.retiring_reply.is_some() { return self.page_retirement_demand(body); }
        Ok(if self.range.is_some() { self.send_demand() } else { RetirementDemand::default() })
    }

    /// 📬️ Whether this owner still has an outstanding or retained page.
    pub fn has_page_request(&self) -> bool { self.range.is_some() }

    /// ♻️ Whether an already consumed reply is retiring under the original Source.
    pub fn page_is_retiring(&self) -> bool { self.retiring_reply.is_some() }

    /// ⏳️ Whether the host still owes the current receipt.
    pub fn waiting(&self) -> bool {
        self.reply.is_none() && self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending)
    }

    /// 📥️ Issues or settles the exact current range while preserving its owned reply.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate_source(cx)?;
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::invariant("current byte read is closing").into());
        }
        let Some(range) = self.range else { return Ok(()) };
        let wake = self.wake.original().ok_or_else(|| ValueError::invariant("current byte read wake retired"))?;
        if let Some(receiver) = self.receiver.as_mut() {
            if self.reply.is_none() {
                self.reply = receiver.take_original(cx)?;
                match self.reply.as_ref() {
                    Some(Ok(bytes)) if exact_reply_size(range.length, bytes.len()) => {}
                    Some(Ok(_)) => return Err(ValueError::invariant("current byte read returned a different extent").into()),
                    Some(Err(_)) => {}
                    None if receiver.is_disconnected() => return Err(ValueError::invariant("current byte reply disconnected").into()),
                    None => { wake.park_while_pending(receiver); }
                }
            } else {
                self.close_receiver(cx)?;
            }
            return Ok(());
        }
        if self.reply.is_some() || self.retiring_reply.is_some() { return Ok(()); }
        let demand = self.send_demand();
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(()); }
        let url = std::str::from_utf8(&self.url[..self.url_length]).map_err(|_| ValueError::invariant("current byte read URL changed"))?;
        let mut request = Some(CurrentByteRangeRequest {
            operation: self.operation, generation: self.generation, revision: self.revision,
            url: url.to_owned(), offset: range.offset as u64, length: range.length as u32,
        });
        let host = self.host.original().ok_or_else(|| ValueError::invariant("current byte read host retired"))?;
        self.receiver = host.current_byte_range_retained(&mut request, wake.waker());
        if let Some(receiver) = self.receiver.as_ref() { wake.park_while_pending(receiver); }
        spend(cx, demand, if self.receiver.is_some() { demand.capacity_bytes } else { 0 })
    }

    /// ⛔️ Whether the host refused this operation's current document read.
    pub fn refused(&self) -> bool { self.reply.as_ref().is_some_and(Result::is_err) }

    /// 📄️ Borrows the exact reply bytes after the receipt receiver has retired.
    pub fn page(&self) -> Option<(usize, &[u8])> {
        if self.receiver.is_some() || self.closing { return None; }
        let range = self.range?;
        let bytes = self.reply.as_ref()?.as_ref().ok()?;
        exact_reply_size(range.length, bytes.len()).then_some((range.offset, bytes.as_slice()))
    }

    /// 🧾️ Quotes surrendering an owned page to the same Source.
    pub fn transfer_page_demand() -> RetirementDemand {
        fixed(size_of::<Option<Reply>>() + size_of::<Option<Range>>() + size_of::<Vec<u8>>())
    }

    /// 📦️ Transfers the exact ready page without copying its payload.
    pub fn transfer_page(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Vec<u8>>, OriginalTurnFailure> {
        self.transfer_page_with_copy(cx, 0)
    }

    /// 📦️ Transfers a page and charges the destination's additional fixed bookkeeping.
    pub fn transfer_page_with_copy(&mut self, cx: &mut StepContext<'_>, copy_bytes: usize) -> Result<Option<Vec<u8>>, OriginalTurnFailure> {
        self.validate_source(cx)?;
        let mut demand = Self::transfer_page_demand();
        demand.copy_bytes = demand.copy_bytes.checked_add(copy_bytes).ok_or_else(|| ValueError::invariant("current byte page destination quote overflow"))?;
        if self.page().is_none() || cx.is_cancelled() || cx.should_yield()
            || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand)
        {
            return Ok(None);
        }
        spend(cx, demand, 0)?;
        self.range = None;
        Ok(self.reply.take().and_then(Result::ok))
    }

    fn page_retirement_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(retiring) = self.retiring_reply.as_ref() {
            if retiring.terminal_is_empty() {
                return Ok(fixed(size_of::<Option<ControlledRetirement<Reply>>>() + size_of::<Option<Range>>()));
            }
            return retiring.next_demand(body);
        }
        Ok(if self.reply.is_some() { fixed(size_of::<Option<Reply>>() + size_of::<Option<ControlledRetirement<Reply>>>()) }
            else if self.range.is_some() { fixed(size_of::<Option<Range>>()) }
            else { RetirementDemand::default() })
    }

    /// ♻️ Returns the owned page before another page can be scheduled.
    pub fn retire_page(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_source(cx)?;
        if self.receiver.is_some() { return Ok(false); }
        if self.range.is_none() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.page_retirement_demand(body)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
        if let Some(retiring) = self.retiring_reply.as_mut() {
            if !retiring.terminal_is_empty() {
                close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?;
                return Ok(false);
            }
            self.retiring_reply = None;
        } else if let Some(reply) = self.reply.take() {
            self.retiring_reply = Some(ControlledRetirement::retain(reply));
            spend(cx, demand, 0)?;
            return Ok(false);
        }
        self.range = None;
        spend(cx, demand, 0)?;
        Ok(true)
    }

    fn close_receiver(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let Some(receiver) = self.receiver.as_mut() else { return Ok(()) };
        let demand = Self::receiver_demand(receiver, body)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
        if receiver.terminal_is_empty() {
            self.receiver = None;
            spend(cx, demand, 0)?;
        } else {
            close_original_effect_step(cx, demand, |effect| {
                let result = receiver.close_step(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
        }
        Ok(())
    }

    /// 📏️ Quotes cancellation or release of the next retained owner.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.waiting() { return Ok(RetainedOriginalHost::cancel_current_byte_range_demand()); }
        if let Some(receiver) = self.receiver.as_ref() { return Self::receiver_demand(receiver, body); }
        if self.range.is_some() { return self.page_retirement_demand(body); }
        if !self.host.terminal_is_empty() { return self.host.next_demand(body); }
        if !self.wake.terminal_is_empty() { return self.wake.next_demand(body); }
        Ok(RetirementDemand::default())
    }

    /// 🛑️ Cancels only this range and retires all of its local owners.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_source(cx)?;
        self.closing = true;
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(self.terminal_is_empty()); }
        if self.waiting() {
            let host = self.host.original().ok_or_else(|| ValueError::invariant("current byte read host retired before cancel"))?;
            let wake = self.wake.original().ok_or_else(|| ValueError::invariant("current byte read wake retired before cancel"))?.waker();
            let receiver = self.receiver.as_mut().ok_or_else(|| ValueError::invariant("current byte read lost its receiver"))?;
            close_original_effect_step(cx, demand, |effect| {
                let result = host.cancel_original_receiver(receiver, &wake, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
        } else if self.receiver.is_some() {
            self.close_receiver(cx)?;
        } else if self.range.is_some() {
            self.retire_page(cx)?;
        } else if !self.host.terminal_is_empty() {
            close_original_effect_step(cx, demand, |effect| self.host.step(body, effect))?;
        } else if !self.wake.terminal_is_empty() {
            close_original_effect_step(cx, demand, |effect| self.wake.step(body, effect))?;
        }
        Ok(self.terminal_is_empty())
    }

    /// 🧹️ Whether all retained custody has been retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.receiver.is_none() && self.reply.is_none() && self.retiring_reply.is_none() && self.range.is_none() &&
            self.host.terminal_is_empty() && self.wake.terminal_is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_ranges_and_replies_must_match_their_declared_extent() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️current-range.json")).unwrap();
        let size = cases["fileLength"].as_u64().unwrap() as usize;
        assert_eq!(cases["maximumPageBytes"].as_u64(), Some(DOCUMENT_CURRENT_BYTE_PAGE_BYTES as u64));
        for row in cases["cases"].as_array().unwrap() {
            let offset = usize::try_from(row["offset"].as_u64().unwrap()).unwrap();
            let length = row["length"].as_u64().unwrap() as usize;
            assert_eq!(page_extent_valid(size, offset, length), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        }
        for row in cases["replies"].as_array().unwrap() {
            let sent = row["sent"].as_u64().unwrap() as usize;
            let received = row["received"].as_u64().unwrap() as usize;
            assert_eq!(exact_reply_size(sent, received), row["accepted"].as_bool().unwrap());
        }
    }
}
