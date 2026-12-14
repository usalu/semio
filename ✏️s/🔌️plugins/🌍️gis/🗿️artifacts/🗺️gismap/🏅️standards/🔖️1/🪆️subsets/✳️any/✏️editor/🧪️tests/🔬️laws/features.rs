//! 🧪️ GIS2D law family with its shared registered context.

#![allow(unused_imports, unused_qualifications)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit/context.rs"]
pub mod context;
mod unit_tests { pub use crate::context; }

include!("../../🎮️commands/🗺️features/🧪️tests/🔬️unit/🦀️.rs");
