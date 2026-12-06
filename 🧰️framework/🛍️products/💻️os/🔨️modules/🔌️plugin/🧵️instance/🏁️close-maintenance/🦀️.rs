//! 🏁️ The close and maintenance ladders of the mounted artifact instance: the close terminal, the reserved-mount and host-event-routing probes and the live-maintenance rotation, run over the borrowed [`LifecycleCtx`] and [`LifecycleRef`] bundles that the composer builds from its own fields. See [ownership and lifecycle](../README.md).
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;

#[path = "🧺️bundle/🦀️.rs"]
mod bundle;
pub use bundle::{LifecycleCtx, LifecycleRef};

#[path = "📣️host-event-routing/🦀️.rs"]
mod host_event_routing;

#[path = "🔖️reserved-mount/🦀️.rs"]
mod reserved_mount;

#[path = "🔒️close-terminal/🦀️.rs"]
mod close_terminal;

#[path = "🔒️close-ladder/🦀️.rs"]
mod close_ladder;

#[path = "🪜️maintenance-ladder/🦀️.rs"]
mod maintenance_ladder;
