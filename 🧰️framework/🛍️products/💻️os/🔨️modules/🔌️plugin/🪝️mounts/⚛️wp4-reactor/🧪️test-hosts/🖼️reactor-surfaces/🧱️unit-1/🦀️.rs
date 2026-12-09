//! 🧪️ Unit 1 of the facade test host of `reactor-surfaces`: out of line because its `#[path]` mounts must not pass through a module directory that does not exist.

use semio_framework::FaultFrom;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_plugin_reactor_surfaces::checkpoint::{CheckpointPack, TaskRestart, admit_restored_actor, checkpoint, restore};
use semio_plugin_reactor_lifecycle::life_instance_registry as plugin_runtime;

#[doc(hidden)]
#[cfg(test)]
#[path = "../../../../../⚛️reactor/📸️checkpoint/🧪️tests/🔬️unit/🦀️.rs"]
pub mod tests;
