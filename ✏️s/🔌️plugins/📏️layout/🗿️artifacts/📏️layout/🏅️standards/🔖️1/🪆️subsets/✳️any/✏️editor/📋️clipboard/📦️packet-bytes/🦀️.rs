//! 📦️ Retains canonical packet bytes as fixed pages and transfers a valid Clipboard string in funded turns.
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneStep, retained_clone_grant_admits};
use semio_framework_value_persistent::list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};

const COPY_BYTES: usize = 256;
const APPEND_CURSOR_BYTES: usize = std::mem::size_of::<usize>();
const HANDOFF_BYTES: usize = 2 * std::mem::size_of::<Option<String>>();

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PacketBytes<const MAX: usize> {
    bytes: PagedList<u8, MAX>,
    text: Option<String>,
    finished: bool,
}

impl<const MAX: usize> PacketBytes<MAX> {
    /// 📏 Quotes page reservation or bounded placement from a retained source slice.
    pub fn append_demand(&self, input_bytes: usize, maximum_body_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if self.text.is_some() || self.finished {
            return Err(ValueError::invariant("Clipboard packet has already started text transfer"));
        }
        if input_bytes > MAX.saturating_sub(self.bytes.len()) {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard packet exceeds its text capacity"));
        }
        if input_bytes == 0 {
            return Ok(RetirementDemand::default());
        }
        if !self.bytes.has_reserved_slot() {
            return Ok(RetirementDemand {
                copy_bytes: self.bytes.next_reserve_copy_byte_demand()?,
                capacity_bytes: self.bytes.next_allocation_bytes()?,
                depth: self.bytes.next_reserve_depth_demand()?,
                ..Default::default()
            });
        }
        let body = maximum_body_bytes.saturating_sub(APPEND_CURSOR_BYTES).clamp(1, COPY_BYTES);
        let count = self.free_slots().min(input_bytes).min(body);
        Ok(RetirementDemand { copy_bytes: APPEND_CURSOR_BYTES + count, depth: 1, ..Default::default() })
    }

    /// 🧱 Copies one paid byte slice and leaves the rest with the original caller.
    pub fn append(&mut self, input: &[u8], offset: &mut usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let remaining = input.get(*offset..).ok_or_else(|| ValueError::invariant("Clipboard packet input offset is invalid"))?;
        if remaining.is_empty() {
            return Ok(true);
        }
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let demand = self.append_demand(remaining.len(), grant.maximum_copy_bytes)?;
        if !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        cx.set_stage("clipboard.encode.packet-bytes");
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if !self.bytes.has_reserved_slot() {
                let progress = match self.bytes.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Ready(progress)) => progress,
                    Ok(PagedListReservationOutcome::Denied) => return Ok(RetainedCloneStep::Progress(Default::default())),
                    Err(PagedListReservationFailure::Work(error)) => return Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let allocated = error.allocated_bytes;
                        return Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress {
                            copied_items: usize::from(allocated != 0 || copied_bytes != 0),
                            copied_bytes,
                            retained_capacity_bytes: allocated,
                            ..Default::default()
                        }));
                    }
                };
                return Ok(RetainedCloneStep::Progress(progress));
            }
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let count = demand.copy_bytes - APPEND_CURSOR_BYTES;
            let copied = self.bytes.extend_reserved_from_slice(&remaining[..count]);
            *offset += copied;
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                copied_items: 1, copied_bytes: APPEND_CURSOR_BYTES + copied, ..Default::default()
            }))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(*offset == input.len())
    }

    /// 📐 Quotes the destination reservation, next UTF-8 segment, or final owner handoff.
    pub fn finish_demand(&self, maximum_body_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if self.finished {
            return Ok(Default::default());
        }
        let Some(text) = &self.text else {
            return Ok(RetirementDemand { capacity_bytes: self.bytes.len(), depth: 1, ..Default::default() });
        };
        if text.len() == self.bytes.len() {
            return Ok(RetirementDemand { copy_bytes: HANDOFF_BYTES, depth: 1, ..Default::default() });
        }
        let start = text.len();
        let leading = *self.bytes.get(start).ok_or_else(|| ValueError::invariant("Clipboard packet byte is missing"))?;
        let width = match leading { 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => 1 };
        let count = (maximum_body_bytes / 2).clamp(width, COPY_BYTES).min(self.bytes.len() - start);
        Ok(RetirementDemand { copy_bytes: count * 2, depth: 1, ..Default::default() })
    }

    /// 🔤 Transfers one valid UTF-8 segment and publishes the completed original String once.
    pub fn finish(&mut self, cx: &mut StepContext<'_>) -> Result<Option<String>, OriginalTurnFailure> {
        if self.finished || cx.should_yield() || cx.is_cancelled() {
            return Ok(None);
        }
        let grant = cx.retained_grant();
        let demand = self.finish_demand(grant.maximum_copy_bytes)?;
        if !retained_clone_grant_admits(grant, demand) {
            return Ok(None);
        }
        cx.set_stage("clipboard.encode.packet-text");
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let Some(text) = self.text.as_mut() else {
                let mut text = String::new();
                text.try_reserve_exact(self.bytes.len()).map_err(|_| {
                    ValueError::literal(ValueRefusalKind::AllocationFailed, "Clipboard text reservation was refused")
                })?;
                let retained_capacity_bytes = text.capacity();
                self.text = Some(text);
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes, ..Default::default() }));
            };
            if text.len() == self.bytes.len() {
                return Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                }));
            }
            let start = text.len();
            let count = demand.copy_bytes / 2;
            let mut scratch = [0; COPY_BYTES];
            for (offset, out) in scratch[..count].iter_mut().enumerate() {
                *out = *self.bytes.get(start + offset).ok_or_else(|| ValueError::invariant("Clipboard packet structure changed"))?;
            }
            let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() };
            let valid = match std::str::from_utf8(&scratch[..count]) {
                Ok(valid) => valid,
                Err(error) if error.error_len().is_none() && start + count < self.bytes.len() => {
                    let prefix = error.valid_up_to();
                    std::str::from_utf8(&scratch[..prefix]).expect("UTF-8 validator identifies a valid prefix")
                }
                Err(_) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard packet has invalid UTF-8").with_retained_progress(receipt)),
            };
            text.push_str(valid);
            receipt.copied_bytes += valid.len();
            Ok(RetainedCloneStep::Progress(receipt))
        })? else { return Ok(None) };
        let step = receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        if matches!(step, RetainedCloneStep::Complete(_)) {
            self.finished = true;
            return Ok(self.text.take());
        }
        Ok(None)
    }

    fn free_slots(&self) -> usize {
        self.bytes.capacity() - self.bytes.len()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
