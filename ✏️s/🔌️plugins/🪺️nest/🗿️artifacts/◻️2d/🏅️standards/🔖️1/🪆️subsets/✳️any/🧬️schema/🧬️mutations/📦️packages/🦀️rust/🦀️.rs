//! 🧬️ The mutation crate of `s.nest.nest2d`.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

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
                pub mod io {
                #[path = "."]
                pub mod text {
                #[path = "../../../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
                pub mod mutations;
                }
                #[path = "."]
                pub mod binary {
                #[path = "../../../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
                pub mod mutations;
                }
                }
                #[path = "."]
                pub mod schema {
                pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot;
                pub use semio_s_artifact_nest_2d_diff::standards::v1::subsets::any::schema::diff;
                #[path = "."]
                pub mod mutations {
                #[path = "../../🦀️.rs"]
                mod component;
                pub use component::*;
                pub use semio_s_artifact_nest_2d_mut_placements::standards::v1::subsets::any::schema::mutations::{move_placements, set_placements, pin_placements, unpin_placements, unplace_placements, support};
                pub use semio_s_artifact_nest_2d_mut_inventory::standards::v1::subsets::any::schema::mutations::{create_part, delete_part, change_part, create_stock, delete_stock, change_stock};
                #[path = "../../🪡️move-stock-anchor/🦀️.rs"]
                pub mod move_stock_anchor;
                #[path = "../../🔢️set-part-quantity/🦀️.rs"]
                pub mod set_part_quantity;
                #[path = "../../🔢️set-stock-quantity/🦀️.rs"]
                pub mod set_stock_quantity;
                #[path = "../../🧷️change-placements/🦀️.rs"]
                pub mod change_placements;
                #[path = "../../🧷️change-copy-states/🦀️.rs"]
                pub mod change_copy_states;
                #[path = "."]
                pub mod change_placement {
                    #[path = "../../🧷️change-placement/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
                #[path = "../../📏️linear-result/🦀️.rs"]
                pub mod linear_result;
                pub mod begin_linear_result { pub use super::linear_result::BeginLinearResult; }
                pub mod append_linear_result { pub use super::linear_result::AppendLinearResult; }
                pub mod seal_linear_result { pub use super::linear_result::SealLinearResult; }
                #[path = "."]
                pub mod change_linear {
                    #[path = "../../📏️change-linear/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    pub use semio_s_artifact_nest_2d_mut_inventory::mutations::set_linear_pins::*;
                    pub use semio_s_artifact_nest_2d_mut_inventory::mutations::set_linear_curve::*;
                    pub use semio_s_artifact_nest_2d_mut_inventory::mutations::set_linear_settings::*;
                    pub use semio_s_artifact_nest_2d_mut_inventory::mutations::set_linear_group_geometry::*;
                }
                #[path = "../../🔢️set-linear-group-quantity/🦀️.rs"]
                pub mod set_linear_group_quantity;
                #[path = "."]
                pub mod resize_stock {
                    #[path = "../../📏️resize-stock/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
                #[path = "."]
                pub mod change_rules {
                    #[path = "../../⚙️change-rules/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../⚙️change-rules/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../⚙️change-rules/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                #[path = "."]
                pub mod replace_content {
                    #[path = "../../🔁️replace-content/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "../../🔁️replace-content/🔺️diff/🦀️.rs"]
                    pub mod diff;
                    #[path = "../../🔁️replace-content/↩️inverse/🦀️.rs"]
                    pub mod inverse;
                }
                }
                }
            }
        }
    }
}
