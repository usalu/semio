//! 👥️ Lowpoly group mutations: create, delete, rename, and change membership.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod create_group {
    #[path = "../🗂️create-group/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🗂️create-group/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🗂️create-group/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod delete_group {
    #[path = "../🗑️delete-group/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🗑️delete-group/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🗑️delete-group/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod rename_group {
    #[path = "../🔤️rename-group/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔤️rename-group/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔤️rename-group/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod change_group_members {
    #[path = "../🧺️change-group-members/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🧺️change-group-members/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🧺️change-group-members/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

