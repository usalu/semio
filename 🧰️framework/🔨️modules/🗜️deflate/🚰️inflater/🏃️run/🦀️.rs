//! 🏃️ Batched inflate over one contiguous input fragment and one output slice, charged exactly as the same calls of [`Inflater::advance`] one at a time. See [`super`].

use super::*;

/// 🎫️ What a run may still spend. Each action costs `copy_overhead` plus the inflater's own copy
/// demand, and one work unit plus `read_work` when it takes a fresh input byte.
#[derive(Clone, Copy, Debug)]
pub struct InflateRunBudget {
    pub actions: usize,
    pub copy_bytes: usize,
    pub copy_overhead: usize,
    pub work: u64,
    pub read_work: u64,
}

/// 🧾️ What a run spent and moved.
#[derive(Clone, Copy, Debug, Default)]
pub struct InflateRun {
    pub actions: usize,
    pub copy_bytes: usize,
    pub work: u64,
    pub read: usize,
    pub written: usize,
    pub done: bool,
}

impl Inflater {
    /// ⏩️ Advances while the budget, `output`, `input` and `continue_work` last. `input_ends` says
    /// that `input` is the rest of the stream; otherwise the run stops when it is used up.
    pub fn advance_run(&mut self, pending: &mut Option<u8>, input: &[u8], input_ends: bool, output: &mut [u8], budget: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> (InflateRun, Result<(), DeflateError>) {
        let mut run = InflateRun::default();
        while run.written < output.len() && run.actions < budget.actions && !run.done {
            let reads = pending.is_none() && run.read < input.len();
            if pending.is_none() && !reads && !input_ends || !continue_work() {
                break;
            }
            let copy_bytes = budget.copy_overhead + self.next_advance_copy_byte_demand();
            let work = 1 + if reads { budget.read_work } else { 0 };
            if copy_bytes > budget.copy_bytes - run.copy_bytes || work > budget.work - run.work {
                break;
            }
            if reads {
                *pending = Some(input[run.read]);
                run.read += 1;
            }
            run.actions += 1;
            run.copy_bytes += copy_bytes;
            run.work += work;
            match self.advance(pending, input_ends && run.read == input.len()) {
                Ok(InflateOutcome::Wrote(byte)) => {
                    output[run.written] = byte;
                    run.written += 1;
                }
                Ok(InflateOutcome::Done) => run.done = true,
                Ok(InflateOutcome::NeedInput) => {}
                Err(error) => return (run, Err(error)),
            }
        }
        (run, Ok(()))
    }
}
