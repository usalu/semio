//! 👷️ Frame build job, handle and completion wake.
//!
//! 🧭️ The files WP3 staged for this crate (`wp3-tools/crate-map.json`) are mounted here from their place in the renderer tree; the renderer root re-exports this crate.

#![recursion_limit = "256"]

use semio_renderer_wgpu_app_runtime::{AppFramePreparation, AppFramePresentation, AppHandle, AppMailbox, FramePreparationStep, frame_child_step, frame_inline_gate, frame_inline_progress, frame_receive_close, frame_received_child, frame_worker_child_step};
use semio_renderer_wgpu_frame_actions::{FrameBuildInputs, FrameDirectives};
use semio_renderer_wgpu_frame_transaction::{AppFrameTransactionStep, FrameTransaction};
use semio_framework_job::{InteractiveJobCloseStep, RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_host_base::{log_debug_diagnostic, log_debug_once_per_transition, renderer_worker_pool};
use std::sync::Arc;

#[path = "../🧵️frame-job/🦀️.rs"]
pub mod frame_job;

pub use frame_job::take_frame_copy_failure;
#[path = "../../../🪙️authority/🖼️frame/🦀️.rs"]
pub mod frame_authority;
#[path = "🚦️frame-demand/🦀️.rs"]
pub mod frame_demand;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../🧪️tests/🚦️frame-demand-and-traces/🦀️.rs"]
mod frame_demand_and_traces_tests;
