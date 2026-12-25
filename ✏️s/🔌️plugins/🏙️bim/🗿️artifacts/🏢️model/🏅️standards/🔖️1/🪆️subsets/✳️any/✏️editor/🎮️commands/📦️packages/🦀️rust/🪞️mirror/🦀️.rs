//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.


#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "."]
        pub mod commands {
            #[path = "."]
            pub mod wall_joins {
                #[path = "../../../🤝️wall-joins/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod split_wall {
                #[path = "../../../✂️split-wall/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod set_property {
                #[path = "../../../🧾️set-property/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod remove_property {
                #[path = "../../../🗃️remove-property/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod select_findings {
                #[path = "../../../🎯️select-findings/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod coordinate {
                #[path = "../../../🤝️coordinate/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod import_issues {
                #[path = "../../../📥️import-issues/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod set_classification {
                #[path = "../../../🗂️set-classification/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod remove_classification {
                #[path = "../../../🗄️remove-classification/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod apply_template {
                #[path = "../../../🧰️apply-template/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod conditions {
                #[path = "../../../🌡️conditions/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod edit_template {
                #[path = "../../../🧮️edit-template/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod edit_classification {
                #[path = "../../../📚️edit-classification/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod search_classification {
                #[path = "../../../🔍️search-classification/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod place_elements {
                #[path = "../../../📍️place-elements/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod place_grid_columns {
                #[path = "../../../🏛️place-grid-columns/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod browse_families {
                #[path = "../../../🪑️browse-families/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod tag_untagged {
                #[path = "../../../🔖️tag-untagged/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod clipboard_actions {
                #[path = "../../../📋️clipboard-actions/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod groups {
                #[path = "../../../👪️groups/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod flip_openings {
                #[path = "../../../🔄️flip-openings/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod view_actions {
                #[path = "../../../👁️view-actions/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod set_override {
                #[path = "../../../🎚️set-override/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}
