//! 🪝️ Companion test crate tests-12 of the plugin SDK partition: hosts the test roots `job_test_hosts`, `plugin_builder_contract_tests_7` (part 2).
//!
//! 🧭️ The test sources stay where they are and are mounted here with `#[path]`; every name they use from the former facade root is spelled with the crate that owns it.

#![recursion_limit = "256"]

#[cfg(test)]
extern crate semio_os_kernel as store;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
extern crate semio_os_kernel as pack;

#[cfg(test)]

#[cfg(test)]
#[path = "../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🦀️.rs"]
pub mod plugin_builder_contract_tests_7;

#[cfg(test)]
#[path = "../../⚛️reactor/🧪️tests/⚛️reactor-driver/🦀️.rs"]
pub(crate) mod reactor_driver;

#[cfg(test)]
#[path = "../../⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs"]
mod documentless_identity_abi;

#[cfg(test)]
#[path = "../../⚛️reactor/🧪️tests/📤️picker/🦀️.rs"]
mod picker_lifecycle;
