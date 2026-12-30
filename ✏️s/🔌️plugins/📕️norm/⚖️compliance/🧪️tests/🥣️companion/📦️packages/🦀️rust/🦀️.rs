//! 🧪️ Shared norm laws: the German texts rule norms call from their tests, and the incremental evaluation laws.

#![allow(async_fn_in_trait)]

#[cfg(test)]
extern crate semio_os_kernel as dsl;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
extern crate semio_os_kernel as store;
#[cfg(test)]
extern crate semio_os_kernel as vcs;
#[cfg(test)]
extern crate semio_framework_value_derive as value_derive;

#[cfg(test)]
pub use semio_s_plugin_norm_compliance::*;

#[path = "../../🗣️german-texts/🦀️.rs"]
pub mod german_texts;

#[cfg(test)]
#[path = "../../../../⚡️incremental-evaluation/🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../⚡️incremental-evaluation/🧪️tests/⏱️latency/🦀️.rs"]
mod latency;
