//! 📣️ Temporarily observes a POSIX cancellation while preparing a cold runtime.
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static SIGNAL: AtomicI32 = AtomicI32::new(0);

unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
}

extern "C" fn cancel(number: i32) { SIGNAL.store(number, Ordering::Relaxed); INTERRUPTED.store(true, Ordering::Relaxed); }

pub struct Interrupt {
    previous_interrupt: usize,
    previous_terminate: usize,
}

impl Interrupt {
    pub fn new() -> Option<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        SIGNAL.store(0, Ordering::Relaxed);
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

    pub fn interrupted(&self) -> bool { INTERRUPTED.load(Ordering::Relaxed) }

    /// 📣️ The number of the signal that interrupted this process, once one arrived.
    pub fn signal(&self) -> Option<i32> { Some(SIGNAL.load(Ordering::Relaxed)).filter(|number| *number != 0) }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        unsafe {
            signal(2, self.previous_interrupt);
            signal(15, self.previous_terminate);
        }
    }
}
