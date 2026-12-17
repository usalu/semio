//! 🚦️ Grid2D rule mutation ownership, including their sparse diffs and inverses.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub mod diff {
    pub use semio_s_artifact_wfc_grid2d_diff::standards::v1::subsets::any::schema::diff::*;
}

pub mod schema {
    pub use semio_s_artifact_wfc_grid2d_snapshot::standards::v1::subsets::any::schema::snapshot;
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
                    #[path = "."]
                    pub mod mutations {
                        #[path = "."]
                        pub mod change_rule {
                            #[path = "../../../🔀️change-rule/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔀️change-rule/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔀️change-rule/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }

                        #[path = "."]
                        pub mod create_rule {
                            #[path = "../../🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }

                        #[path = "."]
                        pub mod delete_rule {
                            #[path = "../../../❌delete-rule/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../❌delete-rule/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../❌delete-rule/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                }
            }
        }
    }
}
