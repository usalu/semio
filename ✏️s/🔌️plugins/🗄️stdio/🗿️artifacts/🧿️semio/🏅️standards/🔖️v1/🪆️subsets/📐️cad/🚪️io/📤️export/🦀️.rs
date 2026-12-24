//! 📤️ The `cad` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `cad` documents out of dwg, dxf, step, and the
//! `CONVERSION` that registers and declares their composer rows.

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

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{serializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![serializer_entry_of::<serializers::artifacts::dxf::v_r12::any::SemioCadToDxf>(), serializer_entry_of::<serializers::artifacts::dwg::v_ac1024::any::SemioCadToDwg>(), serializer_entry_of::<serializers::artifacts::step::v_ap214::any::SemioCadToStep>()]).as_slice()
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
/// 📄️ The file bytes of `cad` in `format`, with what the format could not hold — the one call every domain artifact
/// that projects into a 2D CAD drawing makes, so each standard format has exactly one writer in the repository.
pub fn encode_cad(cad: &semio_s_artifact_stdio_semio_cad::schema::snapshot::SemioCadSnapshot, format: semio_s_artifact_stdio_semio_cad::io::SemioCadFormat) -> Result<semio_framework_diagnostic::notice::Noticed<Vec<u8>>, String> {
    use crate::serializers::artifacts::{dwg::v_ac1024::any::SemioCadToDwg, dxf::v_r12::any::SemioCadToDxf, step::v_ap214::any::SemioCadToStep};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::{Notice, Noticed};
    use semio_plugin::ArtifactSerializer;
    use semio_s_artifact_stdio_semio_cad::{io::SemioCadFormat, schema::snapshot::CadEntity};
    let entities = || cad.entities.iter().chain(cad.blocks.iter().flat_map(|block| &block.entities));
    let dropped = |count: usize, code: &str, en: &str, de: &str| (count > 0).then(|| Notice::new(code, &[("count", count.to_string())], format!("{count} {en}"), format!("{count} {de}")));
    let (bytes, notices) = match format {
        SemioCadFormat::Dxf => (semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&resolve_ready(SemioCadToDxf::serialize(cad)).map_err(|error| error.to_string())?).into_bytes(), Vec::new()),
        SemioCadFormat::Dwg => {
            let inserts = entities().filter(|record| matches!(record.entity, CadEntity::Insert { .. })).count();
            (
                semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&resolve_ready(SemioCadToDwg::serialize(cad)).map_err(|error| error.to_string())?)?,
                [
                    dropped(cad.blocks.len(), "stdio.semio_cad.dwg.blocks-dropped", "block definitions are not written to DWG", "Blockdefinitionen werden nicht nach DWG geschrieben"),
                    dropped(inserts, "stdio.semio_cad.dwg.inserts-dropped", "block references are not written to DWG", "Blockreferenzen werden nicht nach DWG geschrieben"),
                ]
                .into_iter()
                .flatten()
                .collect(),
            )
        }
        SemioCadFormat::Step => {
            let unsupported = entities().filter(|record| !matches!(record.entity, CadEntity::Line { .. } | CadEntity::Circle { .. })).count();
            (
                semio_s_artifact_stdio_contract::part21::write_part21(&resolve_ready(SemioCadToStep::serialize(cad)).map_err(|error| error.to_string())?.to_part21_document()).into_bytes(),
                dropped(unsupported, "stdio.semio_cad.step.entities-dropped", "entities are neither lines nor circles and are not written to STEP", "Objekte sind weder Linien noch Kreise und werden nicht nach STEP geschrieben").into_iter().collect(),
            )
        }
    };
    Ok(Noticed { value: bytes, notices })
}
//#endregion 🔀️Bytes

#[cfg(test)]
#[path = "🧪️tests/🔀️bytes/🦀️.rs"]
mod byte_tests;
