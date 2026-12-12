//! 🧪️ Laws of the incremental norm evaluation: unit behaviour, the incremental-equals-full law and the latency gate.

#![cfg(test)]
#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_plugin_norm_compliance::*;

#[path = "../../../../⚡️incremental-evaluation/🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "../../../../⚡️incremental-evaluation/🧪️tests/⏱️latency/🦀️.rs"]
mod latency;
