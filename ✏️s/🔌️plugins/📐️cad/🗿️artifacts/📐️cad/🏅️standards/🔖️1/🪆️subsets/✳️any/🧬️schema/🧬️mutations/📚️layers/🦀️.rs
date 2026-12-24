//! 📚️ CAD layer mutations: create, delete, rename, reorder, hide, lock, colour and re-material layers.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

//#region 🧩️Modules
#[path = "."]
pub mod create_layer {
    #[path = "../➕create-layer/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../➕create-layer/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../➕create-layer/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod delete_layer {
    #[path = "../🗑️delete-layer/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🗑️delete-layer/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🗑️delete-layer/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod rename_layer {
    #[path = "../🏷️rename-layer/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🏷️rename-layer/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🏷️rename-layer/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod reorder_layer {
    #[path = "../🔀️reorder-layer/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔀️reorder-layer/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔀️reorder-layer/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_layer_hidden {
    #[path = "../👁️change-layer-hidden/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../👁️change-layer-hidden/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../👁️change-layer-hidden/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_layer_locked {
    #[path = "../🔒change-layer-locked/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔒change-layer-locked/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔒change-layer-locked/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_layer_color {
    #[path = "../🎨️change-layer-color/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🎨️change-layer-color/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🎨️change-layer-color/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_layer_material {
    #[path = "../🧱️change-layer-material/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🧱️change-layer-material/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🧱️change-layer-material/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
//#endregion 🧩️Modules
