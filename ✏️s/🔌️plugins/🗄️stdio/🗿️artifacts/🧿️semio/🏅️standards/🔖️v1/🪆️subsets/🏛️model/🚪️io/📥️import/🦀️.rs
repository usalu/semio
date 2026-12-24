//! 📥️ The `model` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `model` documents into bcf, ifc, and the
//! `CONVERSION` that registers and declares their composer rows.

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

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{deserializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry_of::<deserializers::artifacts::ifc::v4::any::SemioModelFromIfc>(), deserializer_entry_of::<deserializers::artifacts::bcf::v2_1::any::SemioModelFromBcf>()]).as_slice()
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
/// 🏛️ `bytes` in `format` read into a building model through this subset's own import leaves.
pub fn decode_model(bytes: &[u8], format: semio_s_artifact_stdio_semio_model::io::SemioModelFormat) -> Result<semio_framework_diagnostic::notice::Noticed<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot>, String> {
    use crate::deserializers::artifacts::{bcf::v2_1::any::SemioModelFromBcf, ifc::v4::any::SemioModelFromIfc};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::Noticed;
    use semio_plugin::ArtifactDeserializer;
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{from_part21_document, STDIO_IFC_DOCUMENT_SCHEMA};
    use semio_s_artifact_stdio_semio_model::io::SemioModelFormat;
    let model = match format {
        SemioModelFormat::Ifc => {
            let document = semio_s_artifact_stdio_contract::part21::parse_part21(std::str::from_utf8(bytes).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
            resolve_ready(SemioModelFromIfc::deserialize(&from_part21_document(STDIO_IFC_DOCUMENT_SCHEMA, &document))).map_err(|error| error.to_string())?
        }
        SemioModelFormat::Bcf => resolve_ready(SemioModelFromBcf::deserialize(&semio_s_artifact_stdio_bcf::standards::v2_1::subsets::any::io::decode_bcf(bytes)?)).map_err(|error| error.to_string())?,
    };
    Ok(Noticed::plain(model))
}
//#endregion 🔀️Bytes
