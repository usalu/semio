//! 📤️ One CAD solid export in bounded turns — one tessellated solid or one STEP face per turn — so the editor reports progress and stops on cancel. See [`super`].

use crate::{append_solid_mesh, cad_step_with_colors, export, turned, z_up_to_y_up, CadSolidExport};
use semio_framework_3d_brep_engine::{Brep, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::CadStyling;
use semio_s_artifact_cad_cad_model::snapshot::{cad_color_channels, cad_format_of_id, CadExportFidelity, CadFormat, CAD_TESSELLATION_TOLERANCE};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_step::geometry::StepExport;

/// 🎬️ What one turn of an export answers.
pub enum CadExportStep {
    /// 📶️ `done` of `total` turns of work are behind.
    Working { done: usize, total: usize },
    /// 🏁️ The file.
    Complete(CadSolidExport),
    /// 🈳️ Nothing could be written: no solid tessellated, or the writer refused.
    Empty,
}

/// 🎬️ The staged export of one set of kernel solids as one format of `CAD_FORMATS`.
pub struct CadSolidExportRun {
    format: &'static CadFormat,
    fidelity: CadExportFidelity,
    stem: String,
    surfaced: Vec<GeometryHandle>,
    stylings: Vec<CadStyling>,
    written: Vec<GeometryHandle>,
    omitted_curves: usize,
    meshes: Vec<SemioMesh>,
    materials: Vec<semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMaterial>,
    layers: Vec<Option<String>>,
    cursor: usize,
    step: Option<StepExport>,
}

impl CadSolidExportRun {
    /// 🚪️ `None` for an id that is not a solid export (`json` is the model space document). `stylings` follows `solids`; a shorter list leaves the rest unstyled.
    pub fn new(kernel: &mut Brep, solids: &[GeometryHandle], stylings: &[CadStyling], format_id: &str, stem: &str) -> Option<Self> {
        let format = cad_format_of_id(format_id)?;
        let fidelity = format.export?;
        let (curves, surfaced): (Vec<GeometryHandle>, Vec<GeometryHandle>) = solids.iter().cloned().partition(|shape| kernel.wire_edge_ids(shape).is_ok());
        let stylings = solids.iter().enumerate().filter(|(_, shape)| surfaced.contains(shape)).map(|(index, _)| stylings.get(index).cloned().unwrap_or_default()).collect();
        let exact = format.id == "step";
        let written = if exact && !curves.is_empty() { solids.to_vec() } else { surfaced.clone() };
        Some(Self { format, fidelity, stem: stem.into(), omitted_curves: if exact { 0 } else { curves.len() }, surfaced, stylings, written, meshes: Vec::new(), materials: Vec::new(), layers: Vec::new(), cursor: 0, step: None })
    }

    fn finish(&self, bytes: Vec<u8>) -> CadExportStep {
        let data = if self.format.binary {
            base64_codec::base64_standard_encode(bytes)
        } else {
            let Ok(text) = String::from_utf8(bytes) else { return CadExportStep::Empty };
            text
        };
        CadExportStep::Complete(CadSolidExport {
            filename: format!("{}.{}", self.stem, self.format.extensions[0]),
            data: DslValue::String(data),
            mime_type: self.format.mime_type.into(),
            encoding: self.format.binary.then(|| "base64".to_string()),
            fidelity: self.fidelity,
            omitted_curves: self.omitted_curves,
        })
    }

    fn step_exact(&mut self, kernel: &Brep) -> CadExportStep {
        if self.written.is_empty() {
            return CadExportStep::Empty;
        }
        let Some(writer) = self.step.as_mut() else {
            let Ok(writer) = StepExport::metres(kernel, &self.written) else { return CadExportStep::Empty };
            let total = writer.remaining();
            self.step = Some(writer);
            return CadExportStep::Working { done: 0, total };
        };
        match writer.step(kernel) {
            Ok(Some(text)) => {
                let colors: Vec<Option<[f64; 3]>> = self.stylings.iter().map(|styling| styling.color.as_deref().and_then(cad_color_channels)).collect();
                self.finish(cad_step_with_colors(&text, &colors).into_bytes())
            }
            Ok(None) => {
                self.cursor += 1;
                CadExportStep::Working { done: self.cursor, total: self.cursor + writer.remaining() }
            }
            Err(_) => CadExportStep::Empty,
        }
    }

    fn encode_mesh(&mut self) -> CadExportStep {
        if self.meshes.is_empty() {
            return CadExportStep::Empty;
        }
        let mut mesh = SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: std::mem::take(&mut self.meshes), materials: std::mem::take(&mut self.materials), textures: Vec::new() };
        if self.format.kind == "gltf" {
            mesh = turned(mesh, z_up_to_y_up);
        }
        let layers = std::mem::take(&mut self.layers);
        let serializers = |mesh: &SemioMeshSnapshot| match self.format.id {
            "ifc" => export::serializers::artifacts::ifc::v4::any::serialize_mesh(mesh, &layers),
            "gltf" => export::serializers::artifacts::gltf::v2_0::any::serialize_mesh(mesh),
            "glb" => export::serializers::artifacts::gltf::v2_0::any::serialize_mesh_binary(mesh),
            "obj" => export::serializers::artifacts::obj::v3_0::any::serialize_mesh(mesh),
            "stl" => export::serializers::artifacts::stl::v_ascii::any::serialize_mesh(mesh),
            "ply" => export::serializers::artifacts::ply::v1_0::any::serialize_mesh(mesh),
            "dwg" => export::serializers::artifacts::dwg::v_ac1024::any::serialize_mesh(mesh),
            "dxf" => export::serializers::artifacts::dxf::v_r12::any::serialize_mesh(mesh),
            "png" => export::serializers::artifacts::png::v1_2::any::serialize_mesh(mesh),
            _ => None,
        };
        match serializers(&mesh) {
            Some(bytes) => self.finish(bytes),
            None => CadExportStep::Empty,
        }
    }

    /// 👣️ One turn over the kernel that built the solids.
    pub fn step(&mut self, kernel: &mut Brep) -> CadExportStep {
        if self.format.id == "step" {
            return self.step_exact(kernel);
        }
        if self.cursor < self.surfaced.len() {
            let styled = matches!(self.format.kind, "gltf" | "ifc");
            let styling = styled.then(|| &self.stylings[self.cursor]);
            let before = self.meshes.len();
            append_solid_mesh(kernel, &self.surfaced[self.cursor], styling, CAD_TESSELLATION_TOLERANCE, &mut self.meshes, &mut self.materials);
            if self.meshes.len() > before {
                self.layers.push(self.stylings[self.cursor].layer.clone());
            }
            self.cursor += 1;
            return CadExportStep::Working { done: self.cursor, total: self.surfaced.len() + 1 };
        }
        self.encode_mesh()
    }
}

/// 🧳️ A staged export that owns the kernel its solids were built in.
pub struct CadExportJob {
    kernel: Brep,
    run: CadSolidExportRun,
}

impl CadExportJob {
    /// 🚪️ Builds the styled solids `collect` answers in a fresh kernel; `None` when there is nothing to write or `format_id` is no solid export.
    pub fn collect(collect: impl FnOnce(&mut Brep) -> Vec<(GeometryHandle, CadStyling)>, format_id: &str, stem: &str) -> Option<Self> {
        let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
        let (solids, stylings): (Vec<GeometryHandle>, Vec<CadStyling>) = collect(&mut kernel).into_iter().unzip();
        if solids.is_empty() {
            return None;
        }
        let run = CadSolidExportRun::new(&mut kernel, &solids, &stylings, format_id, stem)?;
        Some(Self { kernel, run })
    }

    /// 👣️ One turn.
    pub fn step(&mut self) -> CadExportStep {
        self.run.step(&mut self.kernel)
    }
}
