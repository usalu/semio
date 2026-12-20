//! 📥️ The native readers of the fleet status: each one asks an existing status reader, never takes a lease, never loads the graph and never writes, and returns the facts of its section as ordered JSON (an object that is empty when there is nothing to report). A reader that fails is a failed source and leaves its section out; a reader that misses its budget keeps what it published so far.
//!
//! @see ./🟦️.ts the TypeScript twin and oracle, ../🧬️schema/🔣️.json the facts and the policy

#![cfg_attr(windows, feature(windows_by_handle))]

use context::{collect_observed as collect_with, merge, Reader};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::text::policy;
use std::time::Duration;

pub use context::{host_capacity, Base, Context, Event};
pub use fleet::scheduler_roster;

#[path = "🔒️leases/🦀️.rs"]
mod leases;
#[path = "🌡️capacity/🦀️.rs"]
mod capacity;
#[path = "🧭️native/🦀️.rs"]
pub mod native;
#[path = "✂️replica-cut/🦀️.rs"]
pub mod replica_cut;
#[path = "📡️live/🦀️.rs"]
pub mod live;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod live_tests;
#[cfg(test)]
#[path = "🩺️workers/🧪️tests/🦀️.rs"]
mod dump_tests;
#[cfg(test)]
#[path = "🧪️tests/🏗️build-state/🦀️.rs"]
mod build_state_tests;
#[path = "../⌨️command/📊️status/🦀️.rs"]
pub mod status;

use semio_framework_agent_sessions as session_store;
use semio_framework_process_lease_status as lease_status;

const READERS: [(&str, Reader); 16] = [
    ("backlog", replica::read), ("broken", signals::broken::read), ("health", build_state::health::read), ("leases", leases::read),
    ("capacity", capacity::read), ("bazel", build_state::bazel::read), ("storage", build_state::storage::read), ("sealed", signals::sealed::read),
    ("generation", build_state::generation::read), ("scheduler", signals::scheduler::read), ("fleet", fleet::read), ("workers", workers::read),
    ("memory", workers::memory::read), ("cas", build_state::cas::read), ("offload", build_state::offload::read), ("rates", signals::rates::read),
];

/// 🆔️ The ids of the readers in the order the sources are reported.
pub fn ids() -> Vec<&'static str> { READERS.iter().map(|(id, _)| *id).collect() }

/// 🧺️ Runs the readers at once, each with its own budget (a summary gives the readers of the shared store only `interactiveMilliseconds`), and merges what they returned into the facts; a reader that fails, panics or misses its budget is a failed source, never a failed command.
pub fn collect(base: &Base, only: Option<&[&str]>, interactive: bool, timeout: Duration) -> Json { collect_observed(base, only, interactive, timeout, &mut |_| {}) }

/// 🔭️ Like `collect`, telling `observe` about the facts a reader publishes and about every outcome as it happens, so a view fills in while the slower readers still run; setting `Base::cancelled` ends the readers early.
pub fn collect_observed(base: &Base, only: Option<&[&str]>, interactive: bool, timeout: Duration, observe: &mut dyn FnMut(Event<'_>)) -> Json { collect_with(&READERS, base, only, interactive, timeout, observe) }

pub(crate) fn collect_live(base: &Base, only: Option<&[&str]>, timeout: Duration, slots: &context::ReaderSlots, observe: &mut dyn FnMut(Event<'_>)) {
    let _ = context::collect_in_slots(&READERS, base, only, false, timeout, slots, observe);
}

/// 🧾️ The text lines of a section whose format another crate owns (the broken crates and the compile health).
pub fn section_lines(name: &str, section: &Json, language: &str, rows: usize) -> Vec<String> {
    match name { "broken" => signals::broken::lines(section, language, rows), "health" => build_state::health::lines(section, language, rows), _ => Vec::new() }
}
