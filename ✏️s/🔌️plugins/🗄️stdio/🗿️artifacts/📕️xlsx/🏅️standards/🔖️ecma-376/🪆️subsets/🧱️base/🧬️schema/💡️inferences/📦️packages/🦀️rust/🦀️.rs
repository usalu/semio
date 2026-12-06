//! 💡️ The xlsx ecma-376 base inferences with their text and binary codecs.

#![allow(async_fn_in_trait)]
extern crate semio_os_command as protocol;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v_ecma_376 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod base {
                #[path = "."]
                pub mod schema {
                    #[path = "."]
                    pub mod inferences {
                        #[path = "../../🧮️cell-nodes/🦀️.rs"]
                        pub mod cell_nodes;
                        #[path = "../../📐️cell-placement/🦀️.rs"]
                        pub mod cell_placement;
                        #[path = "../../🌿️xml-edits/🦀️.rs"]
                        pub mod xml_edits;
                        #[path = "../../🧮️array-edit/🦀️.rs"]
                        pub mod array_edit;
                        #[path = "../../📚️inventory/🦀️.rs"]
                        pub mod inventory;
                        #[path = "../../🧭️cell-address/🦀️.rs"]
                        pub mod cell_address;
                        #[path = "../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                        #[path = "."]
                        pub mod outline {
                            #[path = "../../🧾outline/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod binary {
                        #[path = "../../../../🚪️io/💾️binary/💡️inferences/🦀️.rs"]
                        pub mod inferences;
                    }
                    #[path = "."]
                    pub mod text {
                        #[path = "../../../../🚪️io/📝️text/💡️inferences/🦀️.rs"]
                        pub mod inferences;
                    }
                }
            }
        }
    }
}
