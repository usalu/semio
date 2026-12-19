//! 📤️ Bounded chunked copy of leased original text into an owned string, with paid closure of every partial owner. See [`super`].

use super::*;
use semio_framework_value::retirement::owned_retirement_birth_bytes;
use semio_framework_value::{close_factory_ticket, factory_ticket_demands, ErasedSnapshotRetirement, OriginalRetirementFailure, OriginalRetirementPoll, RetainedWorkPoll};

fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand {
    RetirementDemand { capacity_bytes: owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() }
}

const CURSOR_BYTES: usize = std::mem::size_of::<usize>();

/// 🪢️ Holds the leased source, the partially copied string and every retirement ticket until paid close.
pub struct DrawingTextTransfer {
    source: Option<DrawingTextSource>,
    content: Option<String>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    copied: usize,
    done: bool,
    progress: RetainedCloneProgress,
    closing: bool,
}

impl DrawingTextTransfer {
    pub fn admit_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<DrawingTextSource>>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }
    pub const fn admit_work_demand() -> u64 {
        1
    }
    pub fn admit(source: &mut Option<DrawingTextSource>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        turn!(effect, "text transfer admission receipt", {
            if source.is_none() || output.is_some() {
                return Err(invalid());
            }
            let demand = Self::admit_demand();
            if !admits(effect, demand, Self::admit_work_demand())? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            pay(effect, Self::admit_work_demand())?;
            *output = Some(Self { source: source.take(), content: Some(String::new()), retirement: None, copied: 0, done: false, progress: Default::default(), closing: false });
            Ok(RetainedCloneStep::Complete(receipt(demand)))
        })
    }
    pub fn progress(&self) -> RetainedCloneProgress {
        self.progress
    }
    fn chunk(&self, body: usize, maximum: u64) -> Result<usize, ValueError> {
        let text = self.source.as_ref().ok_or_else(invalid)?.content.get()?;
        let rest = &text[self.copied..];
        let mut take = rest.len().min(body.saturating_sub(CURSOR_BYTES)).min(usize::try_from(maximum).unwrap_or(usize::MAX));
        while !rest.is_char_boundary(take) {
            take -= 1;
        }
        Ok(if take == 0 { rest.chars().next().map_or(0, char::len_utf8) } else { take })
    }
    fn take_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<DrawingTextTransferOutput>>(), depth: 1, ..Default::default() }
    }
    pub fn next_demand(&self, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.done {
            return Ok((Self::take_demand(), 1));
        }
        let take = self.chunk(body, maximum)?;
        Ok((RetirementDemand { copy_bytes: take + CURSOR_BYTES, capacity_bytes: take, depth: 1, ..Default::default() }, take.max(1) as u64))
    }
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        self.progress = Default::default();
        if self.closing || self.content.is_none() {
            return Err(invalid());
        }
        if self.done {
            return Ok(true);
        }
        let (demand, work) = self.next_demand(body, effect.remaining_work_units()?)?;
        if !admits(effect, demand, work)? {
            return Ok(false);
        }
        pay(effect, work)?;
        let text = self.source.as_ref().ok_or_else(invalid)?.content.get()?;
        let take = demand.capacity_bytes;
        let content = self.content.as_mut().ok_or_else(invalid)?;
        content.reserve_exact(take);
        content.push_str(&text[self.copied..self.copied + take]);
        self.copied += take;
        self.done = self.copied == text.len();
        self.progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: take, ..Default::default() };
        Ok(self.done)
    }
    pub fn take(&mut self, output: &mut Option<DrawingTextTransferOutput>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        turn!(effect, "text transfer handback receipt", {
            if !self.done || self.closing || output.is_some() || self.content.is_none() {
                return Err(invalid());
            }
            let demand = Self::take_demand();
            if !admits(effect, demand, 1)? {
                return Ok(None);
            }
            pay(effect, 1)?;
            let source = self.source.as_ref().ok_or_else(invalid)?;
            *output = Some(DrawingTextTransferOutput { content: self.content.take().ok_or_else(invalid)?, view: source.view, handle: source.handle, owner: source.owner, epoch: source.epoch });
            Ok(Some(receipt(demand)))
        })
    }
    pub fn begin_close(&mut self) {
        self.closing = true;
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.source.is_none() && self.content.is_none() && self.retirement.is_none()
    }
    pub fn next_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(ticket) = &self.retirement {
            return factory_ticket_demands(ticket, body);
        }
        Ok(if self.content.is_some() {
            birth::<String>()
        } else if self.source.is_some() {
            birth::<DrawingTextSource>()
        } else {
            Default::default()
        })
    }
    pub fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(ticket) = &self.retirement {
            return Ok(ticket.next_computational_work(body)?.max(1));
        }
        Ok(u64::from(self.content.is_some() || self.source.is_some()))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 });
        }
        if self.retirement.is_some() {
            return close_factory_ticket(&mut self.retirement, body, effect);
        }
        let before = effect.performed_boundary();
        let result = (|| -> Result<RetainedCloneStep, OriginalRetirementFailure> {
            macro_rules! retire {
                ($field:ident) => {
                    if self.$field.is_some() {
                        let progress = semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| {
                            self.retirement = Some(owner);
                            progress
                        });
                        return Ok(RetainedCloneStep::Progress(progress));
                    }
                };
            }
            retire!(content);
            retire!(source);
            Ok(RetainedCloneStep::Complete(Default::default()))
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text transfer close receipt") })
    }
}
