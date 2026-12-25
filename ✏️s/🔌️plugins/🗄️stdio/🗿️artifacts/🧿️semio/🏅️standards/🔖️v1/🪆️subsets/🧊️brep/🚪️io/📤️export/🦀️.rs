//! 📤️ The `brep` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `brep` documents out of step, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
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
    ENTRIES.get_or_init(|| vec![serializer_entry_of::<serializers::artifacts::step::v_ap214::any::SemioBrepToStep>(), serializer_entry_of::<serializers::artifacts::dwg::v_ac1024::any::SemioBrepToDwg>()]).as_slice()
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

/// 🖊️ DWG mesh export for the BREP artifact.
pub mod dwg {
    use semio_framework_3d_brep_engine::{BrepError, BrepKernel, GeometryHandle};
    struct DwgExporter;
    impl semio_framework_mesh_engine::io::MeshExporter for DwgExporter {
        fn format_kind(&self) -> &'static str {
            "dwg"
        }
        fn export(&self, mesh: &semio_framework_mesh_engine::MeshData) -> Result<Vec<u8>, String> {
            let drawing = semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::mesh_to_dwg_drawing(mesh)?;
            semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::dwg_to_bytes(&drawing)
        }
    }

    /// 📦️ Encodes one tessellated mesh, the closing step of a stepped export.
    pub fn encode(mesh: &semio_framework_mesh_engine::MeshData) -> Result<Vec<u8>, BrepError> {
        semio_framework_mesh_engine::io::MeshExporter::export(&DwgExporter, mesh).map_err(|message| BrepError::Operation(format!("operation failed: {message}")))
    }

    /// 🔐️ Encodes tessellated BREP geometry through the DWG artifact codec.
    pub fn export(kernel: &dyn BrepKernel, shapes: &[GeometryHandle], deflection: f64) -> Result<Vec<u8>, BrepError> {
        kernel.export_mesh(shapes, deflection, &DwgExporter)
    }
}

//#region 🔀️Bytes
/// 📄️ The file bytes of `brep` in `format`, with what the format could not hold.
pub fn encode_brep(brep: &semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot, format: semio_s_artifact_stdio_semio_brep::io::SemioBrepFormat) -> Result<semio_framework_diagnostic::notice::Noticed<Vec<u8>>, String> {
    use crate::serializers::artifacts::{dwg::v_ac1024::any::{brep_dwg_losses, SemioBrepToDwg}, step::v_ap214::any::SemioBrepToStep};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::{Notice, Noticed};
    use semio_plugin::ArtifactSerializer;
    use semio_s_artifact_stdio_semio_brep::io::SemioBrepFormat;
    let dropped = |count: usize, code: &str, en: &str, de: &str| (count > 0).then(|| Notice::new(code, &[("count", count.to_string())], format!("{count} {en}"), format!("{count} {de}")));
    Ok(match format {
        SemioBrepFormat::Step => Noticed::plain(semio_s_artifact_stdio_contract::part21::write_part21(&resolve_ready(SemioBrepToStep::serialize(brep)).map_err(|error| error.to_string())?.to_part21_document()).into_bytes()),
        SemioBrepFormat::Dwg => {
            let (edges, faces) = brep_dwg_losses(brep);
            Noticed {
                value: semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&resolve_ready(SemioBrepToDwg::serialize(brep)).map_err(|error| error.to_string())?)?,
                notices: [
                    dropped(edges, "stdio.semio_brep.dwg.ellipses-dropped", "elliptical edges state no major axis direction and are not written", "elliptische Kanten geben keine Richtung der Hauptachse an und werden nicht geschrieben"),
                    dropped(faces, "stdio.semio_brep.dwg.faces-dropped", "curved, holed or many-sided faces are written as their edges only", "gekrümmte, gelochte oder vielseitige Flächen werden nur als Kanten geschrieben"),
                ]
                .into_iter()
                .flatten()
                .collect(),
            }
        }
    })
}
//#endregion 🔀️Bytes

#[cfg(test)]
#[path = "🧪️tests/🔀️bytes/🦀️.rs"]
mod byte_tests;
