//! 🚪️ IO s.wfc.bitmap (1/✳️any) — `io() -> IoDeclaration`: the native codec, the exact txt and json hops, and the picture hops of
//! [`exchange`]: png, jpg, gif, bmp and tiff as the sample on the way in; the solved output as those, svg and pdf on the way out.

/// 📥️ [`crate::schema::snapshot::WFC_BITMAP_IMPORT_STDIO_KINDS`].
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_BITMAP_IMPORT_STDIO_KINDS
}
/// 📤️ [`crate::schema::snapshot::WFC_BITMAP_EXPORT_STDIO_KINDS`].
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_BITMAP_EXPORT_STDIO_KINDS
}

#[path = "🎨️raster/🦀️.rs"]
pub mod raster;

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;

/// 📥️ One decoder per picture format.
#[path = "."]
pub mod decode {
    #[path = "📥️import/🧩️deserializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
    pub mod png;
    #[path = "📥️import/🧩️deserializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs"]
    pub mod jpg;
    #[path = "📥️import/🧩️deserializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
    pub mod gif;
    #[path = "📥️import/🧩️deserializers/🗿️artifacts/🪟️bmp/🔖️v3/✳️any/🦀️.rs"]
    pub mod bmp;
    #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖼️tiff/🔖️6.0/✳️any/🦀️.rs"]
    pub mod tiff;
}

/// 📤️ One encoder per picture or drawing format.
#[path = "."]
pub mod encode {
    #[path = "📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
    pub mod png;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/♾️any/🦀️.rs"]
    pub mod jpg;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
    pub mod gif;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/🪟️bmp/🔖️v3/✳️any/🦀️.rs"]
    pub mod bmp;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/🖼️tiff/🔖️6.0/✳️any/🦀️.rs"]
    pub mod tiff;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
    pub mod svg;
    #[path = "📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs"]
    pub mod pdf;
}

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::{BitmapMutation, BitmapSnapshot, WFC_BITMAP_DIALECT, WFC_BITMAP_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                let mut rows = vec![
                    serializer_entry::<BitmapSnapshot, export::txt::v_utf_8::any::BitmapIntoTxt>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, import::txt::v_utf_8::any::TxtIntoBitmap>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, export::json::v_rfc8259::any::BitmapIntoJson>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, import::json::v_rfc8259::any::JsonIntoBitmap>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::decode::png::PngIntoBitmap>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::decode::jpg::JpgIntoBitmap>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::decode::gif::GifIntoBitmap>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::decode::bmp::BmpIntoBitmap>(WFC_BITMAP_DIALECT),
                    deserializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::decode::tiff::TiffIntoBitmap>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::png::BitmapIntoPng>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::jpg::BitmapIntoJpg>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::gif::BitmapIntoGif>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::bmp::BitmapIntoBmp>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::tiff::BitmapIntoTiff>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::svg::BitmapIntoSvg>(WFC_BITMAP_DIALECT),
                    serializer_entry::<BitmapSnapshot, crate::standards::v1::subsets::any::io::encode::pdf::BitmapIntoPdf>(WFC_BITMAP_DIALECT),
                ];
                rows.extend(hubs::entries());
                rows
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&crate::pilot_languages()[0]), binary: Some(&crate::pilot_languages()[2]) },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: Some(&crate::pilot_languages()[1]), binary: Some(&crate::pilot_languages()[3]) },
            inferences: None,
            codec: store::bare_artifact_codec::<BitmapSnapshot, BitmapMutation>(WFC_BITMAP_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[path = "🌉️hubs/🦀️.rs"]
pub mod hubs;

pub mod binary {
    pub use semio_s_artifact_wfc_bitmap_tests_shrinks_output_pin::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::binary::diff;
}

pub mod text {
    pub use semio_s_artifact_wfc_bitmap_inferences::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::text::diff;
}


