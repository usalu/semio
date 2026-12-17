//! 🎛️ Grid3D settings mutations and their inverses.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub mod diff { pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::schema::diff::*; }
pub mod schema { pub use crate::standards::v1::subsets::any::schema::*; }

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
                    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    #[path = "."]
                    pub mod mutations {
                        #[path = "."]
                        pub mod change_tile_label {
                            #[path = "../../../📛️change-tile-label/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../📛️change-tile-label/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../📛️change-tile-label/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_solver {
                            #[path = "../../../🎛️change-solver/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🎛️change-solver/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🎛️change-solver/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_tile_media {
                            #[path = "../../../🖼️change-tile-media/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🖼️change-tile-media/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🖼️change-tile-media/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                }
            }
        }
    }
}
