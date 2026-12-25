//! 🧵️ Direct editing in the 3D model window: pure geometry, planners and the pointer session over the framework's
//! engagement pointer. Nothing here touches the document; the editor reducer turns a finished plan into mutations.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_scene as scene;

/// 🪟️ The manifest's window-kind id of the 3D model window. Fixed: its gesture state, the tree panel, the inspector and
/// the results overlay all address the window by it.
pub const WINDOW_KIND_ID: &str = "energy.model.3d";
#[path = "../🫧️transient/🦀️.rs"]
pub mod transient;

#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "🏗️building/🦀️.rs"]
pub mod building;
#[path = "🛠️plan/🦀️.rs"]
pub mod plan;
#[path = "🖱️session/🦀️.rs"]
pub mod session;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
