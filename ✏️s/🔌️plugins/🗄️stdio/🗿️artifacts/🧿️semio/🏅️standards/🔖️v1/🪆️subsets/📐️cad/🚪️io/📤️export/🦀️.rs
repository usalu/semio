//! 📤️ The `cad` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `cad` documents out of dwg, dxf, step, and the
//! `CONVERSION` that registers and declares their io edges.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🔄️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod step {
                #[path = "."]
                pub mod v_ap214 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

use semio_plugin::serializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    serializer_io_entry_of::<serializers::artifacts::dxf::v_r12::any::SemioCadToDxf>(),
    serializer_io_entry_of::<serializers::artifacts::dwg::v_ac1024::any::SemioCadToDwg>(),
    serializer_io_entry_of::<serializers::artifacts::step::v_ap214::any::SemioCadToStep>(),
];
