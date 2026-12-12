//! 💡 Cache-transparency, dependency-hash and incrementality laws of the inference cache over a neutral dependency graph.
#![allow(unused_imports)]
pub use semio_os_inference::*;
use semio_framework_value::retirement::{RetireOwned,RetirementCursor};
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_os_command::TouchedPaths;
use std::any::Any;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
#[path = "🦀️.rs"]
mod tests;
