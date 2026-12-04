//! 📣️ Temporarily observes a POSIX cancellation while preparing a cold runtime.
use std::sync::atomic::{AtomicBool, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
}

extern "C" fn cancel(_: i32) { INTERRUPTED.store(true, Ordering::Relaxed); }

pub(super) struct Interrupt {
    previous_interrupt: usize,
    previous_terminate: usize,
}

impl Interrupt {
    pub(super) fn new() -> Option<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        let handler = cancel as *const () as usize;
        let previous_interrupt = unsafe { signal(2, handler) };
        if previous_interrupt == usize::MAX { return None; }
        let previous_terminate = unsafe { signal(15, handler) };
        if previous_terminate == usize::MAX {
            unsafe { signal(2, previous_interrupt); }
            return None;
        }
        Some(Self { previous_interrupt, previous_terminate })
    }

    pub(super) fn interrupted(&self) -> bool { INTERRUPTED.load(Ordering::Relaxed) }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        unsafe {
            signal(2, self.previous_interrupt);
            signal(15, self.previous_terminate);
        }
    }
}
