//! 🔧️ Surface lane, input wire, render snapshot, deadlines, native caller and browser output adapters.
//!
//! 🧭️ Native and wasm32: the deadline scheduler, the native original-actor caller, the render snapshot with its output loan, the browser original output adapter, the surface lane job and the browser input wire. The module files keep their place in the renderer tree and are mounted here as public modules.

pub use semio_renderer_wgpu_deadlines as deadlines;

#[cfg(not(target_arch = "wasm32"))]
#[path = "../🎟️native-caller/🦀️.rs"]
pub mod native_caller;

pub use semio_renderer_wgpu_render_snapshot as render_snapshot;
pub use semio_renderer_wgpu_browser_output as browser_original_output;
pub use semio_renderer_wgpu_surface_lane as surface_lane;

#[path = "../🎮️input-wire/🦀️.rs"]
pub mod input_wire;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
#[path = "../⌨️native-entrypoint/🎟️launch/🦀️.rs"]
pub mod native_launch;
#[cfg(not(target_arch = "wasm32"))]
#[path = "../🧊️renderer/🚪️native-io/🦀️.rs"]
pub mod native_io;
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_host_base::{renderer_worker_pool, RENDERER_IO_WAKE};

#[cfg(not(target_arch = "wasm32"))]
#[path = "../📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/🦀️.rs"]
pub mod replay_vocabulary;
