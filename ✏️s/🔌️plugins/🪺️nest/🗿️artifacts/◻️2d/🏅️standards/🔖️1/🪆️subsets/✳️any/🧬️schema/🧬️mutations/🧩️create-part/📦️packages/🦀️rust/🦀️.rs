//! 🧩️ The part and stock mutations of `s.nest.nest2d`.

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
                pub use semio_s_artifact_nest_2d_mut_placements::standards::v1::subsets::any::schema::mutations::{move_placements, support};
                #[path = "../../../📌️set-linear-pins/🦀️.rs"]
                pub mod set_linear_pins;
                #[path = "../../../🎯️set-linear-curve/🦀️.rs"]
                pub mod set_linear_curve;
                #[path = "../../../🎛️set-linear-settings/🦀️.rs"]
                pub mod set_linear_settings;
                #[path = "../../../📐️set-linear-group-geometry/🦀️.rs"]
                pub mod set_linear_group_geometry;
                #[path = "../../../🧰️support/kind-restore.rs"]
                pub(crate) mod kind_restore;
                #[path = "."]
                pub mod create_part {
                    #[path = "../../../🧩️create-part/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🧩️create-part/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🧩️create-part/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod delete_part {
                    #[path = "../../../🗑️delete-part/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🗑️delete-part/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🗑️delete-part/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod change_part {
                    #[path = "../../../✏️change-part/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../✏️change-part/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../✏️change-part/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod create_stock {
                    #[path = "../../../🟫️create-stock/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🟫️create-stock/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🟫️create-stock/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod delete_stock {
                    #[path = "../../../🧨️delete-stock/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../🧨️delete-stock/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../🧨️delete-stock/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod change_stock {
                    #[path = "../../../📐️change-stock/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../../📐️change-stock/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../../📐️change-stock/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                }
                }
            }
        }
    }
}
