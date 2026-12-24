//! 📥️ The `image` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `image` documents into bmp, gif, jpg, png, tiff, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod semio {
                #[path = "."]
                pub mod v1 {
                    #[path = "."]
                    pub mod video {
                        #[path = "🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🎬️video/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/🪟️bmp/🔖️v3/✳️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/🖼️tiff/🔖️6.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

#[path = "🧮️bytes/🦀️.rs"]
mod byte_api;
#[cfg(all(feature = "bmp", feature = "gif", feature = "jpg", feature = "tiff"))]
pub use byte_api::decode_image;

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{deserializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![
        deserializer_entry_of::<deserializers::artifacts::png::v1_2::any::SemioImageFromPng>(),
        #[cfg(feature = "jpg")]
        deserializer_entry_of::<deserializers::artifacts::jpg::v_jfif_1_01::any::SemioImageFromJpg>(),
        #[cfg(feature = "gif")]
        deserializer_entry_of::<deserializers::artifacts::gif::v89a::any::SemioImageFromGif>(),
        #[cfg(feature = "bmp")]
        deserializer_entry_of::<deserializers::artifacts::bmp::v_v3::any::SemioImageFromBmp>(),
        #[cfg(feature = "tiff")]
        deserializer_entry_of::<deserializers::artifacts::tiff::v6_0::any::SemioImageFromTiff>(),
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
