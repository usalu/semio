//! 🔧️ Companion test crate tests-11 of the plugin SDK partition: hosts the test roots `original_codec_binding_laws`, `contributed_mutation_wire_tests_host`, `reactor_tasks_test_hosts`, `instance_ladders_test_hosts`, `plugin_builder_contract_tests_6` (part 2).
//!
//! 🧭️ The test sources stay where they are and are mounted here with `#[path]`; every name they use from the former facade root is spelled with the crate that owns it.

#![recursion_limit = "256"]

#[cfg(test)]
extern crate semio_os_kernel as store;
extern crate semio_plugin_testing_laws as app_testing;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
extern crate semio_os_kernel as pack;

#[cfg(test)]

#[cfg(test)]
#[path = "../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/🦀️.rs"]
pub mod plugin_builder_contract_tests_6;

#[cfg(test)]
#[path = "../../⚛️reactor/🧪️tests/⚛️reactor-driver/🦀️.rs"]
pub(crate) mod reactor_driver;
