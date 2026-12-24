//! 📥️ The `cad` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `cad` documents into dwg, dxf, step, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧩️deserializers/🗿️artifacts/🔄️dxf/🔖️r12/✳️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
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
                        #[path = "🧩️deserializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{deserializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry_of::<deserializers::artifacts::dxf::v_r12::any::SemioCadFromDxf>(), deserializer_entry_of::<deserializers::artifacts::dwg::v_ac1024::any::SemioCadFromDwg>(), deserializer_entry_of::<deserializers::artifacts::step::v_ap214::any::SemioCadFromStep>()]).as_slice()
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

//#region 🔀️Bytes
/// 📐️ `bytes` in `format` read into a 2D CAD drawing through this subset's own import leaves, with what was left out.
pub fn decode_cad(bytes: &[u8], format: semio_s_artifact_stdio_semio_cad::io::SemioCadFormat) -> Result<semio_framework_diagnostic::notice::Noticed<semio_s_artifact_stdio_semio_cad::schema::snapshot::SemioCadSnapshot>, String> {
    use crate::deserializers::artifacts::{dwg::v_ac1024::any::SemioCadFromDwg, dxf::v_r12::any::SemioCadFromDxf, step::v_ap214::any::SemioCadFromStep};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::{Notice, Noticed};
    use semio_plugin::ArtifactDeserializer;
    use semio_s_artifact_stdio_semio_cad::io::SemioCadFormat;
    let text = || std::str::from_utf8(bytes).map_err(|error| error.to_string());
    let (cad, source) = match format {
        SemioCadFormat::Dxf => {
            let dxf = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text()?)?;
            let source = dxf.entities.len();
            let cad = resolve_ready(SemioCadFromDxf::deserialize(&dxf)).map_err(|error| error.to_string())?;
            (cad, source)
        }
        SemioCadFormat::Dwg => {
            let dwg = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes)?;
            let source = dwg.drawing.to_native()?.entities.len();
            let cad = resolve_ready(SemioCadFromDwg::deserialize(&dwg)).map_err(|error| error.to_string())?;
            (cad, source)
        }
        SemioCadFormat::Step => {
            let document = semio_s_artifact_stdio_contract::part21::parse_part21(text()?).map_err(|error| error.to_string())?;
            let step = semio_s_artifact_stdio_step::StepSnapshot::from_part21_document(&document);
            let source = step.entities.iter().filter(|entity| ["LINE", "CIRCLE", "ELLIPSE", "B_SPLINE_CURVE_WITH_KNOTS", "POLYLINE", "TRIMMED_CURVE"].contains(&entity.name.as_str())).count();
            let cad = resolve_ready(SemioCadFromStep::deserialize(&step)).map_err(|error| error.to_string())?;
            (cad, source)
        }
    };
    let count = source.saturating_sub(cad.entities.len());
    let notices = (count > 0).then(|| Notice::new("stdio.semio_cad.import.entities-dropped", &[("count", count.to_string())], format!("{count} entities of the file have no 2D CAD counterpart and were left out"), format!("{count} Objekte der Datei haben keine 2D-CAD-Entsprechung und wurden ausgelassen"))).into_iter().collect();
    Ok(Noticed { value: cad, notices })
}
//#endregion 🔀️Bytes
