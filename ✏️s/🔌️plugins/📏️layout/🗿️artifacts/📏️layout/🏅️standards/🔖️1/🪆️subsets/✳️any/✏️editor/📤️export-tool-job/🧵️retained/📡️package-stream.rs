//! 📡️ The Package export's retained host receipt and single owned page.

use std::{mem::size_of, task::Waker};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement};
use semio_plugin::{RetainedOriginalHost, SharedRequestReceiver};
use semio_framework::{Fault, kernel::document_original::{DocumentOriginalPageHeader, DocumentOriginalReceipt, DOCUMENT_ORIGINAL_PAGE_BYTES}};

use super::invalid;
use crate::asset_source::coordinator::PackageAssetPass;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OriginalStep {
    Open,
    Pull { pass: PackageAssetPass, offset: usize, length: u32 },
    Close,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct OriginalDescriptor {
    pub owner: u64,
    pub length: usize,
    pub hash: [u8; 32],
}

pub(super) struct OriginalPage {
    pub pass: PackageAssetPass,
    pub header: DocumentOriginalPageHeader,
    frame: Vec<u8>,
}

impl OriginalPage {
    pub fn contains(&self, pass: PackageAssetPass, offset: usize) -> bool {
        self.pass == pass && self.relative_offset(offset).is_some()
    }

    pub fn read(&self, offset: usize, output: &mut [u8]) -> usize {
        let Some(at) = self.relative_offset(offset) else { return 0; };
        let Some(body) = self.frame.get(self.frame.len().saturating_sub(self.header.length)..) else { return 0; };
        let count = output.len().min(body.len() - at);
        output[..count].copy_from_slice(&body[at..at + count]);
        count
    }

    fn relative_offset(&self, offset: usize) -> Option<usize> {
        let relative = offset.checked_sub(usize::try_from(self.header.offset).ok()?)?;
        (relative < self.header.length).then_some(relative)
    }

    pub fn capacity(&self) -> usize { self.frame.capacity() }

    pub fn into_frame(self) -> Vec<u8> { self.frame }
}

pub(super) enum OriginalAnswer {
    Pending { owner: u64, verified: u64, total: u64 },
    Opened(OriginalDescriptor),
    Page(OriginalPage),
    Closed,
}

pub(super) struct OriginalRound {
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

    pub fn step(&self) -> OriginalStep { self.step }

    pub fn terminal_is_empty(&self) -> bool {
        self.receiver.is_none() && self.reply.is_none() && self.retiring_reply.is_none()
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiver) = self.receiver.as_ref() {
            if receiver.terminal_is_empty() { return Ok(fixed(size_of::<Option<SharedRequestReceiver>>())); }
            return receiver.close_demands(body);
        }
        if let Some(retiring) = self.retiring_reply.as_ref() {
            if retiring.terminal_is_empty() { return Ok(fixed(size_of::<Option<ControlledRetirement<Result<Vec<u8>, Fault>>>>())); }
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
        if !cx.retained_work_can_enter(demand) || cx.retirement_should_yield() { return Ok(()); }
        if let Some(receiver) = self.receiver.as_mut() {
            if receiver.terminal_is_empty() {
                self.receiver = None;
                return spend(cx, demand, 0, 0);
            }
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = receiver.close_step(effect).map_err(Into::into);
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
            if let Some(receiver) = self.receiver.as_mut() { self.reply = receiver.take_original(cx)?; }
        }
        let Some(Ok(frame)) = self.reply.as_ref() else { return Ok(None); };
        if !matches!(frame.first().copied(), Some(0 | 1)) { return Ok(None); }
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
                copy_bytes: size_of::<OriginalAnswer>() + size_of::<Option<Result<Vec<u8>, Fault>>>() + if self.step == OriginalStep::Open { super::package_provider::open_publication_bytes() } else { 0 },
                release_bytes: reply.as_ref().ok().filter(|frame| !matches!(self.step, OriginalStep::Pull { .. }) || frame.first() != Some(&2)).map_or(0, Vec::capacity),
                depth: 1,
                ..Default::default()
            });
        }
        let strings = if self.step == OriginalStep::Open && owner.is_none() { document.len() + link.len() + 32 } else { 0 };
        Ok(RetirementDemand {
            copy_bytes: size_of::<Option<SharedRequestReceiver>>() + strings,
            capacity_bytes: SharedRequestReceiver::admission_capacity_bytes() + strings,
            depth: 1,
            ..Default::default()
        })
    }

    pub fn advance(&mut self, host: &RetainedOriginalHost, document: &str, link: &str, hash: [u8; 32], owner: Option<u64>, poll: bool, cx: &mut StepContext<'_>) -> Result<Option<OriginalAnswer>, OriginalTurnFailure> {
        let demand = self.demand(document, link, owner, cx.retained_grant().maximum_copy_bytes)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(None); }
        if let Some(receiver) = self.receiver.as_mut() {
            if receiver.terminal_is_empty() {
                self.receiver = None;
                spend(cx, demand, 0, 0)?;
            } else if self.reply.is_none() {
                self.reply = receiver.take_original(cx)?;
                if self.reply.is_none() && receiver.is_disconnected() {
                    return Err(invalid("package original host reply disconnected").into());
                }
            } else {
                let grant = cx.retained_grant();
                let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| receiver.close_step(effect))? else { return Ok(None); };
                cx.consume_work(work);
                let result = result?;
                cx.consume_retained(result.progress())?;
            }
            return Ok(None);
        }
        if let Some(reply) = self.reply.as_ref() {
            let frame = reply.as_ref().map_err(|_| invalid("package original host request failed"))?;
            let answer = match accepted(self.step, owner, hash, frame)? {
                ReceiptHeader::Page(header) => {
                    let Some(Ok(frame)) = self.reply.take() else { unreachable!(); };
                    return spend(cx, demand, 0, 0).map(|()| Some(OriginalAnswer::Page(OriginalPage {
                        pass: match self.step { OriginalStep::Pull { pass, .. } => pass, _ => unreachable!() },
                        header,
                        frame,
                    })));
                }
                ReceiptHeader::Answer(answer) => answer,
            };
            let released = frame.capacity();
            self.reply = None;
            spend(cx, demand, 0, released)?;
            return Ok(Some(answer));
        }
        if self.started { return Err(invalid("package original host round already settled").into()); }
        let wake = Waker::noop().clone();
        let receiver = match (self.step, owner, poll) {
            (OriginalStep::Open, None, false) => host.original_open_retained(document.to_owned(), link.to_owned(), hash, wake),
            (_, Some(owner), true) | (OriginalStep::Open, Some(owner), false) => host.original_poll_retained(owner, wake),
            (OriginalStep::Pull { offset, length, .. }, Some(owner), false) => host.original_read_retained(owner, offset as u64, length, wake),
            (OriginalStep::Close, Some(owner), false) => host.original_close_retained(owner, wake),
            _ => return Err(invalid("package original host request has no owner").into()),
        }.map_err(|_| invalid("package original host refused the request"))?;
        self.receiver = Some(receiver);
        self.started = true;
        spend(cx, demand, demand.capacity_bytes, 0)?;
        Ok(None)
    }
}

enum ReceiptHeader { Answer(OriginalAnswer), Page(DocumentOriginalPageHeader) }

fn accepted(step: OriginalStep, expected_owner: Option<u64>, expected_hash: [u8; 32], frame: &[u8]) -> Result<ReceiptHeader, ValueError> {
    if frame.first() == Some(&2) {
        let (header, _) = DocumentOriginalPageHeader::decode(frame).ok_or_else(|| invalid("package original host page is malformed"))?;
        let OriginalStep::Pull { offset, length, .. } = step else { return Err(invalid("unexpected package original host page")); };
        if expected_owner != Some(header.owner) || header.offset != offset as u64 || header.length != length as usize {
            return Err(invalid("package original host page changed its owner or extent"));
        }
        return Ok(ReceiptHeader::Page(header));
    }
    let receipt = DocumentOriginalReceipt::decode(frame).ok_or_else(|| invalid("package original host receipt is malformed"))?;
    let answer = match (step, receipt) {
        (_, DocumentOriginalReceipt::Pending { owner, verified, total })
            if owner != 0 && expected_owner.is_none_or(|expected| expected == owner) => OriginalAnswer::Pending { owner, verified, total },
        (OriginalStep::Open, DocumentOriginalReceipt::Opened { owner, length, hash })
            if owner != 0 && expected_owner.is_none_or(|expected| expected == owner) && hash == expected_hash => {
                let length = usize::try_from(length).ok().filter(|length| *length <= u32::MAX as usize).ok_or_else(|| invalid("package original host source exceeds ZIP extent"))?;
                OriginalAnswer::Opened(OriginalDescriptor { owner, length, hash })
            }
        (OriginalStep::Close, DocumentOriginalReceipt::Closed { owner }) if expected_owner == Some(owner) => OriginalAnswer::Closed,
        (OriginalStep::Open, DocumentOriginalReceipt::Missing { .. }) => return Err(invalid("the committed Package original link is unavailable")),
        (_, DocumentOriginalReceipt::Failure { .. }) => return Err(invalid("package original host refused the selected source")),
        _ => return Err(invalid("package original host receipt changed its owner or request")),
    };
    Ok(ReceiptHeader::Answer(answer))
}

pub(super) fn page_length(total: usize, offset: usize) -> Result<u32, ValueError> {
    total.checked_sub(offset).filter(|extent| *extent != 0).map(|extent| extent.min(DOCUMENT_ORIGINAL_PAGE_BYTES) as u32)
        .ok_or_else(|| invalid("package original read exceeds its committed extent"))
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand, capacity: usize, release: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, released_bytes: release })?;
    cx.consume_fuel(1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        step: String,
        receipt: String,
        owner: Option<u64>,
        receipt_owner: u64,
        hash_matches: Option<bool>,
        offset: Option<usize>,
        page_offset: Option<u64>,
        valid: bool,
    }

    #[test]
    fn original_receipts_keep_the_selected_owner_and_page_extent() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("🔣️package-stream.json")).unwrap();
        for case in cases {
            let hash = [3; 32];
            let step = match case.step.as_str() {
                "open" => OriginalStep::Open,
                "pull" => OriginalStep::Pull { pass: PackageAssetPass::Replay, offset: case.offset.unwrap(), length: 3 },
                "close" => OriginalStep::Close,
                _ => panic!("unknown fixture request"),
            };
            let owner = case.receipt_owner;
            let response = match case.receipt.as_str() {
                "opened" => DocumentOriginalReceipt::Opened { owner, hash: if case.hash_matches.unwrap() { hash } else { [4; 32] }, length: 11 },
                "missing" => DocumentOriginalReceipt::Missing { link_known: true },
                "page" => DocumentOriginalReceipt::Page { owner, offset: case.page_offset.unwrap(), bytes: vec![1, 2, 3] },
                "pending" => DocumentOriginalReceipt::Pending { owner, verified: 0, total: 0 },
                "closed" => DocumentOriginalReceipt::Closed { owner },
                _ => panic!("unknown fixture receipt"),
            };
            let bytes = response.encode().expect("bounded fixture receipt");
            assert_eq!(accepted(step, case.owner, hash, &bytes).is_ok(), case.valid, "{} {}", case.step, case.receipt);
        }
    }
}
