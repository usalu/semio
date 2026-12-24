//! 📤️ The `image` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `image` documents out of bmp, gif, jpg, pdf, png, svg, tiff, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod semio {
                #[path = "."]
                pub mod v1 {
                    #[path = "."]
                    pub mod document {
                        #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                    #[path = "."]
                    pub mod video {
                        #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🎬️video/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[cfg(feature = "jpg")]
            #[path = "."]
            pub mod jpg {
                #[path = "."]
                pub mod v_jfif_1_01 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[cfg(feature = "gif")]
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
            #[cfg(feature = "bmp")]
            #[path = "."]
            pub mod bmp {
                #[path = "."]
                pub mod v_v3 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🪟️bmp/🔖️v3/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[cfg(feature = "svg")]
            #[path = "."]
            pub mod svg {
                #[path = "."]
                pub mod v1_1 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[cfg(feature = "pdf")]
            #[path = "."]
            pub mod pdf {
                #[path = "."]
                pub mod v1_7 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[cfg(feature = "tiff")]
            #[path = "."]
            pub mod tiff {
                #[path = "."]
                pub mod v6_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🖼️tiff/🔖️6.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

#[path = "🧮️bytes/🦀️.rs"]
mod byte_api;
#[cfg(all(feature = "bmp", feature = "gif", feature = "jpg", feature = "pdf", feature = "svg", feature = "tiff"))]
pub use byte_api::encode_image;

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{serializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![
        serializer_entry_of::<serializers::artifacts::png::v1_2::any::SemioImageToPng>(),
        #[cfg(feature = "jpg")]
        serializer_entry_of::<serializers::artifacts::jpg::v_jfif_1_01::any::SemioImageToJpg>(),
        #[cfg(feature = "gif")]
        serializer_entry_of::<serializers::artifacts::gif::v89a::any::SemioImageToGif>(),
        #[cfg(feature = "bmp")]
        serializer_entry_of::<serializers::artifacts::bmp::v_v3::any::SemioImageToBmp>(),
        #[cfg(feature = "tiff")]
        serializer_entry_of::<serializers::artifacts::tiff::v6_0::any::SemioImageToTiff>(),
        #[cfg(feature = "svg")]
        serializer_entry_of::<serializers::artifacts::svg::v1_1::any::SemioImageToSvg>(),
        #[cfg(feature = "pdf")]
        serializer_entry_of::<serializers::artifacts::pdf::v1_7::any::SemioImageToPdf>(),
    ]).as_slice()
}

/// 🔌️ Registers and declares this direction's composer rows; consumers name it in `register` / `declaration`.
pub const CONVERSION: SemioConversion = SemioConversion { declare, register };

fn declare(builder: ArtifactDeclarationBuilder<DeclarationReady>) -> ArtifactDeclarationBuilder<DeclarationReady> {
    static COMPOSERS: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    builder.composers(semio_s_artifact_stdio_semio_base::semio_written(entries(), &COMPOSERS))
}

fn register() {
    register_composer_entries(entries()).expect("static Stdio registration must be available and conflict-free");
}

#[cfg(test)]
#[path = "🧪️tests/🌉️hub-conversions/🦀️.rs"]
mod hub_conversion_tests;
