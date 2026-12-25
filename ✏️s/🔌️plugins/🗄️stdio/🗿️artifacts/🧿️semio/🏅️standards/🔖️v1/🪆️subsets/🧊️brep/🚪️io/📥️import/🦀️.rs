//! 📥️ The `brep` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `brep` documents into step, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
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
    ENTRIES.get_or_init(|| vec![deserializer_entry_of::<deserializers::artifacts::step::v_ap214::any::SemioBrepFromStep>(), deserializer_entry_of::<deserializers::artifacts::dwg::v_ac1024::any::SemioBrepFromDwg>()]).as_slice()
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

/// 🖊️ DWG mesh import for the BREP artifact.
pub mod dwg {
    use semio_framework_3d_brep_engine::{BrepError, BrepKernel, GeometryHandle};
    struct DwgImporter;
    impl semio_framework_mesh_engine::io::MeshImporter for DwgImporter {
        fn format_kind(&self) -> &'static str {
            "dwg"
        }
        fn import(&self, bytes: &[u8]) -> Result<semio_framework_mesh_engine::MeshData, String> {
            let drawing = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::dwg_from_bytes(bytes)?;
            semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_drawing_to_mesh(&drawing)
        }
    }

    /// 📖️ Decodes the mesh of a DWG file, the opening step of a stepped import.
    pub fn decode(data: &[u8]) -> Result<semio_framework_mesh_engine::MeshData, BrepError> {
        semio_framework_mesh_engine::io::MeshImporter::import(&DwgImporter, data).map_err(|message| BrepError::Operation(format!("operation failed: {message}")))
    }

    /// 🕸️ Imports a DWG mesh into the BREP artifact's kernel.
    pub fn import(kernel: &mut dyn BrepKernel, data: &[u8], tolerance: f64) -> Result<GeometryHandle, BrepError> {
        kernel.import_mesh(data, tolerance, &DwgImporter)
    }
}

//#region 🔀️Bytes
/// 🧊️ `bytes` in `format` read into a boundary representation through this subset's own import leaves.
pub fn decode_brep(bytes: &[u8], format: semio_s_artifact_stdio_semio_brep::io::SemioBrepFormat) -> Result<semio_framework_diagnostic::notice::Noticed<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>, String> {
    use crate::deserializers::artifacts::{dwg::v_ac1024::any::brep_from_dwg_drawing, step::v_ap214::any::SemioBrepFromStep};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::{Notice, Noticed};
    use semio_plugin::ArtifactDeserializer;
    use semio_s_artifact_stdio_semio_brep::io::SemioBrepFormat;
    Ok(match format {
        SemioBrepFormat::Step => {
            let document = semio_s_artifact_stdio_contract::part21::parse_part21(std::str::from_utf8(bytes).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
            Noticed::plain(resolve_ready(SemioBrepFromStep::deserialize(&semio_s_artifact_stdio_step::StepSnapshot::from_part21_document(&document))).map_err(|error| error.to_string())?)
        }
        SemioBrepFormat::Dwg => {
            let (brep, left_out) = brep_from_dwg_drawing(&semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::dwg_from_bytes(bytes)?);
            let notices = (left_out > 0).then(|| Notice::new("stdio.semio_brep.dwg.entities-dropped", &[("count", left_out.to_string())], format!("{left_out} drawing entities have no boundary representation and were left out"), format!("{left_out} Zeichnungsobjekte haben keine Randdarstellung und wurden ausgelassen"))).into_iter().collect();
            Noticed { value: brep, notices }
        }
    })
}
//#endregion 🔀️Bytes
