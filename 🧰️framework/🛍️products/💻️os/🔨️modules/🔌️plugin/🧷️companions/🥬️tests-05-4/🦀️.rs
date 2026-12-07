//! 🥬️ Companion test crate tests-05 of the plugin SDK partition: hosts the test root `plugin_runtime_plugin_builder_contract_support_1` (part 4), the upper layer over the foundation hosted by `tests-05-5`.
//!
//! 🧭️ The test sources stay where they are and are mounted here with `#[path]`; every name they use from the former facade root is spelled with the crate that owns it.

#![recursion_limit = "256"]

extern crate semio_os_kernel as store;
extern crate semio_plugin_testing_laws as app_testing;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;
extern crate semio_os_kernel as dsl;

#[path = "../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🦀️.rs"]
pub mod plugin_runtime_plugin_builder_contract_support_1;

pub(crate) use semio_plugin_tests_05::job_close_fixture;
