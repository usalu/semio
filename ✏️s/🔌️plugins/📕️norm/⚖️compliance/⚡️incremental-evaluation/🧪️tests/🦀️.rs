//! ⚡️ Incremental evaluation and latency laws against the public compliance API.

pub use semio_s_plugin_norm_compliance::*;
use semio_s_plugin_norm_compliance::incremental_evaluation::*;
use semio_framework_value::{DslValue, FromValue, ToValue};
use std::collections::HashSet;
use std::future::Future;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::task::{Context, Poll};
extern crate semio_framework_value_derive as value_derive;

#[path = "🔬️unit/🦀️.rs"]
mod tests;

#[path = "⏱️latency/🦀️.rs"]
mod latency;
