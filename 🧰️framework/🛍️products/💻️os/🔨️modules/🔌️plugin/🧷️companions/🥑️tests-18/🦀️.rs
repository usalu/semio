//! 🥑️ Companion test crate tests-18 of the plugin SDK partition: hosts the test roots `declarations_fixture_tests`, `declaration_fixture_mutations`, `artifact_admission_tests`.
//!
//! 🧭️ The test sources stay where they are and are mounted here with `#[path]`; every name they use from the former facade root is spelled with the crate that owns it.

#[cfg(any(test, feature = "test-support"))]
extern crate semio_os_kernel as store;
#[cfg(any(test, feature = "test-support"))]
extern crate semio_os_kernel as protocol;
#[cfg(any(test, feature = "test-support"))]
extern crate semio_os_kernel as dsl;
#[cfg(any(test, feature = "test-support"))]
extern crate semio_os_kernel as pack;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🔬️declarations-fixture/🦀️.rs"]
pub mod declarations_fixture_tests;
#[cfg(any(test, feature = "test-support"))]
#[path = "../../🧪️tests/🛰️declaration-channels/🦀️.rs"]
pub mod declaration_fixture_mutations;
#[cfg(test)]
#[path = "../../🏗️builder/🧪️tests/🪪️artifact-admission/🦀️.rs"]
pub mod artifact_admission_tests;
