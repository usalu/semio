//! 🔗️ The paired WFC3D slot connection mutations.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub mod diff {
    pub use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::diff::*;
}
pub mod schema {
    pub use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::*;
}
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[cfg(test)]
                pub use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::{examples, io};
                #[path = "."]
                pub mod schema {
                    #[path = "."]
                    pub mod mutations {
                        #[path = "."]
                        pub mod connect_slots {
                            #[path = "../../🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod disconnect_slots {
                            #[path = "../../../✂️disconnect-slots/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../✂️disconnect-slots/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../✂️disconnect-slots/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../📚️examples/🚪️two-room-corridor/🧪️tests/🧩️example/🦀️.rs"]
mod two_room_corridor_tests;
#[cfg(test)]
#[path = "../../../../../📚️examples/🧱️wall-roof-facade-strip/🧪️tests/🧩️example/🦀️.rs"]
mod wall_roof_facade_strip_tests;
