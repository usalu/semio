//! 🧪️ Unit 1 of the facade test host of `reactor-tasks`: out of line because its `#[path]` mounts must not pass through a module directory that does not exist.

#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs"]
mod job_render_binding_tests;

#[cfg(test)]
use semio_plugin_reactor_tasks::{tasks_fixed_slots::REACTOR_TASK_SLOTS, tasks_render_bindings::JobRenderBindingRegistry};
