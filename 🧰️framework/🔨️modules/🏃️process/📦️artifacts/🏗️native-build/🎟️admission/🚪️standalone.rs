//! 🚪️ The standalone `semio-build-scheduler` executable: the scheduler of `🦀️.rs` plus the one fact only a standalone build has, the digest of the inputs it was compiled from.
//!
//! The scheduler module is also compiled into `repo`, which is its own `RUSTC_WRAPPER` inside a native Cargo session; that copy carries no build-time environment, so the digest proof lives here.
//! @see 🔖️scheduler/🟦️.ts

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]

use std::process::ExitCode;

#[path = "🦀️.rs"]
mod scheduler;
#[cfg(windows)]
pub(crate) use scheduler::windows_child;

fn main() -> ExitCode {
    if matches!(std::env::args_os().nth(1).as_deref(), Some(value) if value == "--semio-scheduler-source") {
        println!("{}", option_env!("SEMIO_SCHEDULER_SOURCE_DIGEST").unwrap_or(""));
        return ExitCode::SUCCESS;
    }
    scheduler::main()
}
