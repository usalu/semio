//! 🛑️ Observes the termination request of the operating system (SIGINT and SIGTERM on POSIX, the console control events on Windows) so the daemon can save its state and release its lock.
//! @see https://pubs.opengroup.org/onlinepubs/9799919799/functions/signal.html

use std::sync::atomic::{AtomicBool, Ordering};

static REQUESTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
mod hook {
    use super::{Ordering, REQUESTED};
    unsafe extern "C" { fn signal(number: i32, handler: usize) -> usize; }
    extern "C" fn request(_: i32) { REQUESTED.store(true, Ordering::Relaxed); }
    pub fn install() { let handler = request as *const () as usize; unsafe { signal(2, handler); signal(15, handler); } }
}

#[cfg(windows)]
mod hook {
    use super::{Ordering, REQUESTED};
    #[link(name = "kernel32")]
    unsafe extern "system" { fn SetConsoleCtrlHandler(handler: usize, add: i32) -> i32; }
    extern "system" fn request(_: u32) -> i32 { REQUESTED.store(true, Ordering::Relaxed); 1 }
    pub fn install() { unsafe { SetConsoleCtrlHandler(request as *const () as usize, 1); } }
}

/// 🛑️ Starts observing the termination request of this process.
pub fn install() { REQUESTED.store(false, Ordering::Relaxed); hook::install(); }

/// 🛑️ Tells whether the termination of this process was requested.
pub fn requested() -> bool { REQUESTED.load(Ordering::Relaxed) }
