//! 🧶️ remodeling calibration mutations: camera calibration, rig extrinsic, ground control point and frame prior leaves (part 3).

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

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
                    #[path = "."]
                    pub mod mutations {
                        #[path = "."]
                        pub mod create_gcp {
                            #[path = "../🧿create-gcp/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../🧿create-gcp/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../🧿create-gcp/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod delete_gcp {
                            #[path = "../🚮delete-gcp/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../🚮delete-gcp/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../🚮delete-gcp/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod set_frame_prior {
                            #[path = "../🧭️set-frame-prior/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../🧭️set-frame-prior/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../🧭️set-frame-prior/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod discard_frame_prior {
                            #[path = "../🧽️discard-frame-prior/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../🧽️discard-frame-prior/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../🧽️discard-frame-prior/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                }
            }
        }
    }
}
