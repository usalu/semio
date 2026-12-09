//! 🪛️ Companion test crate tests-09 of the plugin SDK partition: hosts the test roots `segmented_download_contract`, `app_commands_tests_host`, `job_tool_run_host_2`, `testing_fixtures_test_hosts`, `plugin_builder_contract_tests_5` (part 2).
//!
//! 🧭️ The test sources stay where they are and are mounted here with `#[path]`; every name they use from the former facade root is spelled with the crate that owns it.

#![recursion_limit = "256"]

#[cfg(test)]
extern crate semio_os_kernel as store;
#[cfg(test)]
extern crate semio_plugin_testing_laws as app_testing;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
extern crate semio_os_kernel as pack;

#[cfg(test)]

#[cfg(test)]
#[path = "../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🦀️.rs"]
pub mod plugin_builder_contract_tests_5;
#[cfg(test)]
#[path = "../../🧪️tests/🛟️typed-start-fault-completion-alias/🦀️.rs"]
pub mod typed_start_fault_completion_alias;
