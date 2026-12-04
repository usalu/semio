//! 🪢️ The wasip2 WIT bridge of the plugin reactor.

extern crate semio_os_kernel as store;

#[cfg(any(test, all(target_arch = "wasm32", target_env = "p2")))]
#[path = "📥️pending-events/🦀️.rs"]
mod pending_events;

#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
#[path = "🪢️bridge/🦀️.rs"]
pub mod wit_bridge;

#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
#[path = "🎟️event-lift/🦀️.rs"]
pub mod event_lift;

#[cfg(any(test, all(target_arch = "wasm32", target_env = "p2")))]
#[path = "📤️wire-payload/🦀️.rs"]
mod wire_payload;

#[doc(hidden)]
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
pub mod tests;
