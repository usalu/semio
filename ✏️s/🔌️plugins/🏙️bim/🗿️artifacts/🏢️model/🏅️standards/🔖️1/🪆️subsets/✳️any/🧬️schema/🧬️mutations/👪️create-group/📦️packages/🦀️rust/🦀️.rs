//! 🧭️ mut-any-192 of `semio-s-artifact-bim-model` — a path-preserving carve of the artifact root mounts.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as schema;
extern crate semio_framework_value_derive as value_derive;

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
                        #[path = "../../🦀️.rs"]
                        pub mod create_group;
                        #[path = "../../../👪️delete-group/🦀️.rs"]
                        pub mod delete_group;
                        #[path = "../../../👪️set-group/🦀️.rs"]
                        pub mod set_group;
                    }
                }
            }
        }
    }
}
