//! 📤️ The `animation` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `animation` documents out of gif, gltf, mp4, and the
//! `CONVERSION` that registers and declares their io edges.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

#[path = "."]
pub mod serializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod gif {
            #[path = "."]
            pub mod v89a {
                #[path = "."]
                pub mod any {
                    #[path = "🧵️serializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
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
                    #[path = "🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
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
                    #[path = "🧵️serializers/🗿️artifacts/🎥️mp4/🔖️isobmff/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
            }
        }
    }
}

use semio_plugin::serializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    serializer_io_entry_of::<serializers::artifacts::gltf::v2_0::any::SemioAnimationToGltf>(),
    serializer_io_entry_of::<serializers::artifacts::mp4::v_isobmff::any::SemioAnimationToMp4>(),
    serializer_io_entry_of::<serializers::artifacts::gif::v89a::any::SemioAnimationToGif>(),
];
