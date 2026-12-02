//! 🧬️ The xlsx ecma-376 base model: schema, snapshot and diff with their text, binary and SQLite codecs.

#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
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
                    #[path = "../../🦀️.rs"]
                    mod component;
                    pub use component::*;
                    pub use semio_s_artifact_stdio_xlsx_base_vocabulary as vocabulary;
                    #[path = "../../🛡️refusal/🦀️.rs"]
                    pub mod refusal;
                    #[path = "../../🏗️construction/🦀️.rs"]
                    pub mod construction;
                    #[path = "../../🧮️calculation/🦀️.rs"]
                    pub mod calculation;
                    #[path = "../../🧮️calculation/📋️shared-formula/🦀️.rs"]
                    pub mod shared_formula;
                    #[path = "."]
                    pub mod snapshot {
                        #[path = "../../📸️snapshot/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                    #[path = "."]
                    pub mod inferences {
                        #[path = "../../💡️inferences/📘️workbook/🦀️.rs"]
                        pub mod workbook;
                        #[path = "../../💡️inferences/🧮️array-formula/🦀️.rs"]
                        pub mod array_formula;
                    }
                    #[path = "."]
                    pub mod diff {
                        #[path = "../../🔺️diff/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "../../../🚪️io/💾️binary/🦀️.rs"]
                    pub mod binary;
                    #[path = "../../../🚪️io/📝️text/🦀️.rs"]
                    pub mod text;
                    #[path = "../../../🚪️io/🪶️sqlite/🦀️.rs"]
                    pub mod sqlite;
                }
            }
        }
    }
}
