//! ♾️ OS infinite family glue.

// 🌉️ `target_arch = "wasm32"` is TRUE for `wasm32-wasip2` too; this alias only feeds the browser
// wasm-bindgen async-fn codegen in this crate's session bridges, so it is narrowed to exclude the
// WASI component target.
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
extern crate semio_framework_async as wasm_bindgen_futures;
extern crate semio_os_kernel as dsl;

extern crate self as infinite;

//#region 🔖️KernelModuleAliases
pub use semio_os_kernel::os_dsl;
pub use semio_os_kernel::os_pack;
pub use semio_os_kernel::os_spr;
/// 🧬️ Components still use former kernel path names (`crate::os_store` / `os_dsl` / `os_spr`).
pub use semio_os_kernel::os_store;
pub use semio_os_kernel::os_vcs;
//#endregion 🔖️KernelModuleAliases

#[cfg(any(test, not(all(target_arch = "wasm32", target_env = "p2"))))]
#[path = "../../🦀️.rs"]
mod component;
#[cfg(any(test, not(all(target_arch = "wasm32", target_env = "p2"))))]
pub use component::*;

// 🌍️ The `world` facade re-exports producer crates the manifest declares for every target but `wasm32-wasip2`, and no component
// guest uses it, so the mount follows the manifest.
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[path = "../../🌍️world/🦀️.rs"]
pub mod world;

pub use semio_os_infinite_board::*;
