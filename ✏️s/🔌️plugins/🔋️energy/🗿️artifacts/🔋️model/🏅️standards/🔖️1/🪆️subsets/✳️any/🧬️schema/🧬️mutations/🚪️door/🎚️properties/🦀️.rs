//! 🚪️ Energy model mutation domain `door-properties`: `change-door-surface`, `change-door-construction`, `change-door-area`, `change-door-height`, `change-door-sill-height`, `replace-door-vertices`

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_plugin_energy_engine_geometry as geometry;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;

#[path = "."]
pub mod change_door_surface {
    #[path = "../🛗️change-surface/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🛗️change-surface/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🛗️change-surface/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🛗️change-surface/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_door_construction {
    #[path = "../🪜️change-construction/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🪜️change-construction/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🪜️change-construction/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🪜️change-construction/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_door_area {
    #[path = "../🚏️change-area/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🚏️change-area/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🚏️change-area/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🚏️change-area/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_door_height {
    #[path = "../⛩️change-height/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../⛩️change-height/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../⛩️change-height/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../⛩️change-height/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_door_sill_height {
    #[path = "../🕌️change-sill-height/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🕌️change-sill-height/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🕌️change-sill-height/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🕌️change-sill-height/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod replace_door_vertices {
    #[path = "../🧵️replace-vertices/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🧵️replace-vertices/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🧵️replace-vertices/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🧵️replace-vertices/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

pub use change_door_surface::{change_door_surface, ChangeDoorSurface};
pub use change_door_construction::{change_door_construction, ChangeDoorConstruction};
pub use change_door_area::{change_door_area, ChangeDoorArea};
pub use change_door_height::{change_door_height, ChangeDoorHeight};
pub use change_door_sill_height::{change_door_sill_height, ChangeDoorSillHeight};
pub use replace_door_vertices::{replace_door_vertices, ReplaceDoorVertices};
