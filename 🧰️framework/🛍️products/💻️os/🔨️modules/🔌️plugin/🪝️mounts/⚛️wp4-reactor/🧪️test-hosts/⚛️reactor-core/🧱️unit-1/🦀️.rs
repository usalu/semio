//! 🧪️ Unit 1 of the facade test host of `reactor-core`: out of line because its `#[path]` mounts must not pass through a module directory that does not exist.

#[cfg(test)]
use semio_plugin_reactor_core::terminal_command_ingress;

#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️shell-fault-frame/🦀️.rs"]
mod shell_fault_frame_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/📦️package-assets/🦀️.rs"]
mod package_asset_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️command-ingress-terminal/🦀️.rs"]
mod command_ingress_terminal_tests;
#[doc(hidden)]
#[path = "../../../../../⚛️reactor/🧪️tests/⚛️reactor-driver/🦀️.rs"]
pub mod reactor_driver;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️m1-m2-reactor/🦀️.rs"]
mod m1_m2_reactor_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️reconcile-budget/🦀️.rs"]
mod reconcile_budget_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️reconcile-spin/🦀️.rs"]
mod reconcile_spin_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🧺️turn-patch-batch/🦀️.rs"]
mod turn_patch_batch_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🚚️more-work-drive/🦀️.rs"]
mod more_work_drive_tests;
#[cfg(test)]
#[path = "../../../../../⚛️reactor/🧪️tests/🔬️extension-continuation/🦀️.rs"]
mod extension_continuation_tests;
#[cfg(test)]
#[path="../../../../../⚛️reactor/🎟️context/🌉️call/🧪️tests/🔌️registry/🦀️.rs"]
mod original_registered_job_loan_tests;
