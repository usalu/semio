//! 🧭️ Energy model mutation domain `selection`: `move-selection`, and the geometry kernel it shares with the 3D window's planners.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_mut_boundary as boundary_mutations;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_artifact_energy_model_mut_fenestration_geometry as fenestration_geometry_mutations;
extern crate semio_s_artifact_energy_model_mut_surface_properties as surface_properties_mutations;
extern crate semio_s_artifact_energy_model_mut_zone as zone_mutations;
extern crate semio_s_plugin_energy_engine_geometry as engine_geometry;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_scene as scene;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

#[path = "🧮️kernel/🦀️.rs"]
pub mod kernel;

#[path = "."]
pub mod move_selection {
    #[path = "↔️move/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "↔️move/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "↔️move/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "↔️move/↩️inverse/🦀️.rs"]
    pub mod inverse;
    #[path = "↔️move/🎯️targets/🦀️.rs"]
    mod targets;
}

pub use move_selection::{move_selection, MoveSelection};
