//! 📥️ The `model` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `model` documents into bcf, ifc, and the
//! `CONVERSION` that registers and declares their io edges.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod ifc {
                #[path = "."]
                pub mod v4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧩️deserializers/🗿️artifacts/🏗️ifc/🔖️4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod bcf {
                #[path = "."]
                pub mod v2_1 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧩️deserializers/🗿️artifacts/💬️bcf/🔖️2.1/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

use semio_plugin::deserializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    deserializer_io_entry_of::<deserializers::artifacts::ifc::v4::any::SemioModelFromIfc>(),
    deserializer_io_entry_of::<deserializers::artifacts::bcf::v2_1::any::SemioModelFromBcf>(),
];
