//! 🚚️ `semio-s-artifact-nest-3d-mut-placements`: the placement mutations and the helpers every leaf shares.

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
        #[path = "../../../🧰️support/🦀️.rs"]
        mod support;
        pub use support::*;
        #[path = "."]
        pub mod change_placement {
            #[path = "../../../🧷️change-placement/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod change_placements {
            #[path = "../../../🧷️change-placements/🦀️.rs"]
            mod component;
            pub use component::*;
        }
        #[path = "."]
        pub mod move_placements {
            #[path = "../../../🚚️move-placements/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../🚚️move-placements/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../🚚️move-placements/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod set_placements {
            #[path = "../../../🎯️set-placements/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../🎯️set-placements/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../🎯️set-placements/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod pin_placements {
            #[path = "../../../📌️pin-placements/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../📌️pin-placements/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../📌️pin-placements/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod unpin_placements {
            #[path = "../../../📍️unpin-placements/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../📍️unpin-placements/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../📍️unpin-placements/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod unplace_placements {
            #[path = "../../../📤️unplace-placements/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../../📤️unplace-placements/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../../📤️unplace-placements/↩️inverse/🦀️.rs"]
            mod inverse;
        }
    }
}
