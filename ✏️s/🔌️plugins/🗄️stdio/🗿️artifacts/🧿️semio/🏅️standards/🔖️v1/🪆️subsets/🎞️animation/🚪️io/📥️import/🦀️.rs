//! 📥️ The `animation` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `animation` documents into gif, gltf, mp4, and the
//! `CONVERSION` that registers and declares their io edges.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

#[path = "."]
pub mod deserializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod gif {
            #[path = "."]
            pub mod v89a {
                #[path = "."]
                pub mod any {
                    #[path = "🧩️deserializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
            }
        }
        #[path = "."]
        pub mod gltf {
            #[path = "."]
            pub mod v2_0 {
                #[path = "."]
                pub mod any {
                    #[path = "🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
            }
        }
        #[path = "."]
        pub mod mp4 {
            #[path = "."]
            pub mod v_isobmff {
                #[path = "."]
                pub mod any {
                    #[path = "🧩️deserializers/🗿️artifacts/🎥️mp4/🔖️isobmff/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
            }
        }
    }
}

use semio_plugin::deserializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    deserializer_io_entry_of::<deserializers::artifacts::gltf::v2_0::any::SemioAnimationFromGltf>(),
    deserializer_io_entry_of::<deserializers::artifacts::mp4::v_isobmff::any::SemioAnimationFromMp4>(),
    deserializer_io_entry_of::<deserializers::artifacts::gif::v89a::any::SemioAnimationFromGif>(),
];
