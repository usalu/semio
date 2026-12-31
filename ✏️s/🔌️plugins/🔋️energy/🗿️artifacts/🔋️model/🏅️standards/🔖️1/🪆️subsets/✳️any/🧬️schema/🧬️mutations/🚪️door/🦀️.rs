//! 🚪️ Energy model mutation domain `door`: `create-door`, `delete-door`, `rename-door`

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use semio_s_artifact_energy_model_native_mutations::retained;
use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;

#[path = "."]
pub mod create_door {
    #[path = "🛎️create/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "🛎️create/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "🛎️create/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "🛎️create/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "🗝️delete/🛂️restore/🦀️.rs"]
mod restore_guard;
pub use restore_guard::DoorRestoreGeometryGuard;

#[path = "."]
pub mod delete_door {
    #[path = "🗝️delete/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "🗝️delete/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "🗝️delete/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "🗝️delete/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod rename_door {
    #[path = "🔐️rename/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "🔐️rename/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "🔐️rename/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "🔐️rename/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

pub use create_door::{create_door, CreateDoor};
pub use delete_door::{delete_door, DeleteDoor};
pub use rename_door::{rename_door, RenameDoor};
