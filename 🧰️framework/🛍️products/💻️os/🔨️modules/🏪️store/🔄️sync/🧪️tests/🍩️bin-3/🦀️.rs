//! 🍩️ Companion test crate `os-store-sync-tests-3`: the native Store sync actor laws (folder, payload references, socket reactor, host close).
//!
//! 🧭️ The tests use the public API of the Store crates and the `testing` hooks of the native actor.
#![cfg(all(test, not(target_arch = "wasm32")))]

#[path = "../../🖥️native/🧪️tests/🔬️unit/🦀️.rs"]
mod unit_tests;
#[path = "../../🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs"]
mod payload_reference_law;
#[path = "../../🖥️native/🧪️tests/🔬️echo-suppression-pin/🦀️.rs"]
mod echo_suppression_pin;
#[path = "../../🖥️native/🧪️tests/🌐️document-socket-reactor/🦀️.rs"]
mod document_socket_reactor_tests;
#[path = "../../🖥️native/🧪️tests/🚪️host-close/🦀️.rs"]
mod host_close_laws;

#[path = "../../🖥️native/🧪️tests/🔬️folder-secure/🦀️.rs"]
mod folder_secure_laws;

#[path = "../../📬️artifact-mailbox/🧪️atomic.rs"]
mod atomic_mailbox_laws;

#[path = "🧪️catalog-bridge.rs"]
mod catalog_bridge;
