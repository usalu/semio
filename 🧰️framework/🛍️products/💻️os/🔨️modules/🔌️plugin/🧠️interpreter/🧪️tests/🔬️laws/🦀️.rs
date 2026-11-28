//! 🧪️ Companion white-box laws of `semio-plugin-interpreter`.

#![cfg(test)]
#![allow(unused_imports, unused_qualifications)]


#[path = "../🔬️core-laws/🦀️.rs"]
mod core_laws;

#[path = "../🔬️metering/🦀️.rs"]
mod metering;

#[path = "../🔬️host-import/🦀️.rs"]
mod host_import;

#[path = "../🔬️numeric-execution/🦀️.rs"]
mod numeric_execution;

#[path = "../🔬️instance-opening/🦀️.rs"]
mod instance_opening;

#[path = "../🔬️throughput/🦀️.rs"]
mod throughput;
