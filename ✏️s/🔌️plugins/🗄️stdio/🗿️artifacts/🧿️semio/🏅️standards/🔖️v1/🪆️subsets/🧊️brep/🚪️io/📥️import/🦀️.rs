//! 📥️ The `brep` subset's import conversions: the deserializer leaves that carry `s.stdio.semio` `brep` documents into step, and the
//! `CONVERSION` that registers and declares their io edges.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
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

use semio_plugin::deserializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    deserializer_io_entry_of::<deserializers::artifacts::step::v_ap214::any::SemioBrepFromStep>(),
];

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
