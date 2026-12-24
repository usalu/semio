//! 📤️ The `drawing` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `drawing` documents out of dwg, dxf, png, svg, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

#[cfg(test)]
#[path = "🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🧪️tests/🔬️unit/🦀️.rs"]
mod png_raster_oracle;

    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod semio {
                #[path = "."]
                pub mod v1 {
                    #[path = "."]
                    pub mod image {
                        #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                    #[path = "."]
                    pub mod document {
                        #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod svg {
                #[path = "."]
                pub mod v1_1 {
                    #[path = "."]
                    pub mod any {
                        pub use semio_s_artifact_stdio_semio_drawing_svg_export::SemioDrawingToSvg;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        pub use semio_s_artifact_stdio_semio_drawing_png_export::*;
                    }
                }
            }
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
        }
    }

use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed;
use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{serializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![serializer_entry_of::<serializers::artifacts::svg::v1_1::any::SemioDrawingToSvg>(), serializer_entry_of::<serializers::artifacts::dxf::v_r12::any::SemioDrawingToDxf>(), serializer_entry_of::<serializers::artifacts::png::v1_2::any::SemioDrawingToPng>()]).as_slice()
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

/// 🌐️ The DXF or DWG bytes of a world drawing (y up, a map or model space), written with its coordinates as they are.
pub fn encode_world_drawing(drawing: &semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, format: SemioDrawingFormat) -> Result<Vec<u8>, String> {
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;
    match format {
        SemioDrawingFormat::Dxf => Ok(semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&crate::serializers::artifacts::dxf::v_r12::any::dxf_from_drawing(drawing, DrawingAxis::World).map_err(|e| e.to_string())?).into_bytes()),
        SemioDrawingFormat::Dwg => semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&crate::serializers::artifacts::dwg::v_ac1024::any::dwg_from_drawing(drawing, DrawingAxis::World).map_err(|e| e.to_string())?),
        SemioDrawingFormat::Svg | SemioDrawingFormat::Png | SemioDrawingFormat::Pdf => Err("semio/drawing world export: only dxf and dwg carry world coordinates | Weltkoordinaten tragen nur dxf und dwg".into()),
    }
}

/// 📄️ The file bytes of the page drawing `drawing` in `format` — the one call every domain artifact that projects
/// into a drawing makes, so each standard format has exactly one writer in the repository.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_drawing(drawing: &semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, format: SemioDrawingFormat) -> Result<Vec<u8>, String> {
    Ok(encode_drawing_reporting(drawing, format)?.value)
}

/// 🩹️ [`encode_drawing`] with what had to be adjusted for the format.
pub fn encode_drawing_reporting(drawing: &semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, format: SemioDrawingFormat) -> Result<Noticed<Vec<u8>>, String> {
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;
    use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};
    match format {
        SemioDrawingFormat::Svg => {
            let svg = semio_s_artifact_stdio_semio_drawing_svg_export::svg_from_drawing(drawing).map_err(|e| e.to_string())?;
            Ok(Noticed { value: svg.value.export_utf8()?, notices: svg.notices })
        }
        SemioDrawingFormat::Dxf => {
            let dxf = crate::serializers::artifacts::dxf::v_r12::any::dxf_from_drawing_reporting(drawing, DrawingAxis::Page).map_err(|e| e.to_string())?;
            Ok(dxf.map(|dxf| semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&dxf).into_bytes()))
        }
        SemioDrawingFormat::Dwg => {
            let dwg = crate::serializers::artifacts::dwg::v_ac1024::any::dwg_from_drawing_reporting(drawing, DrawingAxis::Page).map_err(|e| e.to_string())?;
            Ok(Noticed { value: semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&dwg.value)?, notices: dwg.notices })
        }
        SemioDrawingFormat::Pdf => semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.7"),
        SemioDrawingFormat::Png => {
            let mut rasterizer = DrawingRasterizer::new(drawing).map_err(|e| e.to_string())?;
            while rasterizer.step().map_err(|e| e.to_string())? {}
            let raster = rasterizer.finish();
            Ok(Noticed { value: encode_raster_png(raster.value)?, notices: raster.notices })
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod codec_tests;

#[cfg(test)]
#[path = "🧪️tests/🌉️hub-conversions/🦀️.rs"]
mod hub_conversion_tests;
