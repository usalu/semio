//! 🏛️ Daemon laws: the wire, the supervisor and the control surface driven through real frames, processes, sockets and views.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json

#[cfg(test)]
use dashboard_daemon::{clients, control, fleet, lifecycle, supervisor};
#[cfg(test)]
use dashboard_wire::{client, ipc, journal, lease, ready, replay, transport};

#[cfg(test)]
#[path = "../🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "../🧊️integration/🦀️.rs"]
mod integration;
