//! 🧩️ `semio-s-artifact-nest-3d-mut-inventory`: the part and container mutations.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_schema::{diff, Nest3dSnapshot};

#[path = "."]
pub mod schema {
    pub use semio_s_artifact_nest_3d_schema::schema::*;

    #[path = "."]
    pub mod mutations {
        pub use semio_s_artifact_nest_3d_mut_placements::schema::mutations::*;
        #[path = "."]
        pub mod change_copy_states {
            #[path = "../../../🧷️change-copy-states/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod create_part {
            #[path = "../../../🧩️create-part/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod delete_part {
            #[path = "../../../🗑️delete-part/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod change_part {
            #[path = "../../../🔧️change-part/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../🔧️change-part/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../🔧️change-part/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod create_container {
            #[path = "../../../📦️create-container/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod delete_container {
            #[path = "../../../🧹️delete-container/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod change_container {
            #[path = "../../../🛠️change-container/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../🛠️change-container/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../🛠️change-container/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod resize_container {
            #[path = "../../../📐️resize-container/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod scale_mesh_container {
            #[path = "../../../📏️scale-mesh-container/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod set_part_metadata {
            #[path = "../../../🏷️set-part-metadata/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod set_part_quantity {
            #[path = "../../../🔢️set-part-quantity/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod change_obstacle {
            #[path = "../../../🚧️change-obstacle/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod set_container_metadata {
            #[path = "../../../🏷️set-container-metadata/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod set_container_quantity {
            #[path = "../../../🔢️set-container-quantity/🦀️.rs"]
            mod component;
            pub use component::*;
        }
    }
}
