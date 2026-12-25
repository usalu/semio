//! 🎈️ Energy model mutation domain `window-layer-gas`: `rename-gas-material`, `change-gas-material-thickness`, `change-gas-material-gas`, `create-gas-material`, `delete-gas-material`.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;

#[path = "."]
pub mod create_gas_material {
    #[path = "../🫧️create-gas/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🫧️create-gas/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🫧️create-gas/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🫧️create-gas/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod delete_gas_material {
    #[path = "../💨️delete-gas/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../💨️delete-gas/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../💨️delete-gas/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../💨️delete-gas/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod rename_gas_material {
    #[path = "../🔘️rename-gas/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔘️rename-gas/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🔘️rename-gas/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔘️rename-gas/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_gas_material_thickness {
    #[path = "../🟣️change-gas-thickness/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🟣️change-gas-thickness/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🟣️change-gas-thickness/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🟣️change-gas-thickness/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_gas_material_gas {
    #[path = "../🟤️change-gas-type/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🟤️change-gas-type/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🟤️change-gas-type/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🟤️change-gas-type/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

pub use create_gas_material::{create_gas_material, CreateGasMaterial};
pub use delete_gas_material::{delete_gas_material, DeleteGasMaterial};
pub use rename_gas_material::{rename_gas_material, RenameGasMaterial};
pub use change_gas_material_thickness::{change_gas_material_thickness, ChangeGasMaterialThickness};
pub use change_gas_material_gas::{change_gas_material_gas, ChangeGasMaterialGas};
