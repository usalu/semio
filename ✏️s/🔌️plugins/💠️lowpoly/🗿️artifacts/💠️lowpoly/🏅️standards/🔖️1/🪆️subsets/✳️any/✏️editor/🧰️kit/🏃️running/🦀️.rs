//! 🏃️ The staged commands this program instance is computing right now, so a window can offer to cancel the newest one: the
//! command work holds a [`RunningJob`] while it runs and dropping it takes the job off the list.

use std::cell::RefCell;

thread_local! {
    static RUNNING: RefCell<Vec<(u64, u64)>> = const { RefCell::new(Vec::new()) };
}

/// 🎫️ One running staged command, named by its operation id and generation.
#[derive(Debug)]
pub struct RunningJob(u64, u64);

impl RunningJob {
    pub fn begin(operation_id: u64, generation: u64) -> Self {
        RUNNING.with(|running| running.borrow_mut().push((operation_id, generation)));
        Self(operation_id, generation)
    }
}

impl Drop for RunningJob {
    fn drop(&mut self) {
        RUNNING.with(|running| running.borrow_mut().retain(|job| *job != (self.0, self.1)));
    }
}

/// 🔎️ The operation id and generation of the staged command started last that still runs.
pub fn newest() -> Option<(u64, u64)> {
    RUNNING.with(|running| running.borrow().last().copied())
}
