#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "owner-suite.rs"]
mod suite;

#[cfg(all(test, target_arch = "wasm32"))]
#[path = "nonexistent.rs"]
mod disabled;
