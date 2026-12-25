//! ✋️ The placement mutations of `s.nest.nest2d`: move, set, pin, unpin and unplace.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
pub mod diff {
    pub use super::standards::v1::subsets::any::schema::diff::*;
}
pub mod mutations {
    pub use super::standards::v1::subsets::any::schema::mutations::*;
}

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot;
                pub use semio_s_artifact_nest_2d_diff::standards::v1::subsets::any::schema::diff;
                #[path = "."]
                pub mod mutations {
                #[path = "../../../🧰️support/🦀️.rs"]
                pub mod support;
                #[path = "."]
                pub mod move_placements {
                    #[path = "../../../✋️move-placements/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../✋️move-placements/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../✋️move-placements/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod set_placements {
                    #[path = "../../../🧲️set-placements/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🧲️set-placements/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🧲️set-placements/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod pin_placements {
                    #[path = "../../../📌️pin-placements/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../📌️pin-placements/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../📌️pin-placements/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod unpin_placements {
                    #[path = "../../../🔓️unpin-placements/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🔓️unpin-placements/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🔓️unpin-placements/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod unplace_placements {
                    #[path = "../../../📤️unplace-placements/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../📤️unplace-placements/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../📤️unplace-placements/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                }
                }
            }
        }
    }
}
