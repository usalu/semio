//! 📤️ The `brep` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `brep` documents out of step, and the
//! `CONVERSION` that registers and declares their io edges.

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
                    #[path = "🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🔺️mesh/🦀️.rs"]
                    pub mod mesh;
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

use semio_plugin::serializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    serializer_io_entry_of::<serializers::artifacts::semio::v1::mesh::SemioBrepToMesh>(),
    serializer_io_entry_of::<serializers::artifacts::step::v_ap214::any::SemioBrepToStep>(),
];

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
