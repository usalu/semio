//! 🧪️ Integration tests of the `s.fem.fem2d` play app editor that drive the whole mounted app through the shared `context` harness.

#![recursion_limit = "256"]

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

#[path = "../🧰️context/🦀️.rs"]
pub mod context;
#[path = "../../🎮️commands/📍️add-nodal-load/🧪️tests/🔬️unit/🦀️.rs"]
mod add_nodal_load;
#[path = "../../🎮️commands/⚪️add-node/🧪️tests/🔬️unit/🦀️.rs"]
mod add_node;
#[path = "../../🎮️commands/⏬️add-prescribed-displacement/🧪️tests/🔬️unit/🦀️.rs"]
mod add_prescribed_displacement;
#[path = "../../🎮️commands/〰️add-edge-load/🧪️tests/🔬️unit/🦀️.rs"]
mod add_edge_load;
#[path = "../../🎮️commands/🌡️add-thermal-load/🧪️tests/🔬️unit/🦀️.rs"]
mod add_thermal_load;
#[path = "../../🎮️commands/🔘️add-point-load/🧪️tests/🔬️unit/🦀️.rs"]
mod add_point_load;
#[path = "../../🎮️commands/🕸️set-mesh-settings/🧪️tests/🔬️unit/🦀️.rs"]
mod set_mesh_settings;
#[path = "../../🎮️commands/🛡️add-support/🧪️tests/🔬️unit/🦀️.rs"]
mod add_support;
#[path = "../../🎮️commands/🧱️add-edge-support/🧪️tests/🔬️unit/🦀️.rs"]
mod add_edge_support;
#[path = "../../🎮️commands/🧶️add-mesh-size/🧪️tests/🔬️unit/🦀️.rs"]
mod add_mesh_size;
#[path = "../../🎮️commands/🧹️remove-mesh-size/🧪️tests/🔬️unit/🦀️.rs"]
mod remove_mesh_size;
#[path = "../../🎮️commands/🩹️patch-mesh-size/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_mesh_size;
#[path = "../../🎮️commands/🧪️tests/🗨️form-requests/🦀️.rs"]
mod form_requests;
#[path = "../../🧪️tests/🔬️unit/🦀️.rs"]
mod editor_unit;
#[path = "../🔬️media-ports/🦀️.rs"]
mod media_ports;
#[path = "../../🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs"]
mod gumball;
#[path = "../../🎭️modes/✏️edit/🪟️windows/🧱️model/🧪️tests/🔬️unit/🦀️.rs"]
mod model_window;
#[path = "../../🎮️commands/🩹️patch-combination/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_combination;
#[path = "../../🎮️commands/🩹️patch-element/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_element;
#[path = "../../🎮️commands/🩹️patch-load/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_load;
#[path = "../../🎮️commands/🩹️patch-load-case/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_load_case;
#[path = "../../🎮️commands/🩹️patch-material/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_material;
#[path = "../../🎮️commands/🩹️patch-node/🧪️tests/🔬️unit/🦀️.rs"]
mod patch_node;
#[path = "../⚖️declared-verbs/🦀️.rs"]
mod declared_verbs;
#[path = "../⏱️command-cost/🦀️.rs"]
mod command_cost;
