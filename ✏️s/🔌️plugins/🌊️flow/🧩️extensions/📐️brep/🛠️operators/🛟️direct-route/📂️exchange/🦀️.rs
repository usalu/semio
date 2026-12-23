//! 📂️ Stepped plans behind the import, export, sew, heal, face-from-wire and conversion operators. Keys: ImportStep, ImportObj, ImportStl, ImportDwg, ExportStep, ExportObj, ExportStl, ExportDwg, Sew, Heal, ConicFace, PlanarConicFace, PlanarFacePoints, ConvertToNurbs.
//!
//! The six exchange formats and DWG run here alone: the direct path drains the same stages the retained path steps.

use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_engine::{Brep, GeometryHandle, SteppedMeshExport, SteppedMeshImport};
use semio_framework_mesh_engine::io::binary::BinaryStlWriter;
use semio_framework_mesh_engine::io::text::ObjTextWriter;
use semio_framework_mesh_engine::MeshData;
use semio_framework_value::DslValue;
use semio_os_flow_mesh::{decode_base64, encode_base64};
use semio_s_artifact_stdio_step_geometry::geometry::{StepExport, StepSolidImport};
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_channel_number, read_geometry, read_text};

use super::super::staged::{noticed, object, text, Ledger, Plan, Stages};

const RECORDS: usize = 4096;
const BASE64_BYTES: usize = 48 * 1024;

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(operation: &str) -> Option<Plan> {
    match operation {
        "ExportStep" => Some(export_step as Plan),
        "ExportStl" => Some(export_stl as Plan),
        "ExportObj" => Some(export_obj as Plan),
        "ExportDwg" => Some(export_dwg as Plan),
        "ImportStep" => Some(import_step as Plan),
        "ImportStl" => Some(import_stl as Plan),
        "ImportObj" => Some(import_obj as Plan),
        "ImportDwg" => Some(import_dwg as Plan),
        _ => None,
    }
}

struct StepText {
    shape: GeometryHandle,
    export: Option<StepExport>,
}

impl Stages for StepText {
    fn step(&mut self, kernel: &mut Brep, _: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        let Some(export) = self.export.as_mut() else {
            self.export = Some(StepExport::new(kernel, std::slice::from_ref(&self.shape)).map_err(|error| map_kernel_error(&error))?);
            return Ok(None);
        };
        Ok(export.step(kernel).map_err(|error| map_kernel_error(&error))?.map(|document| object([("step", text(document))])))
    }

    fn remaining(&self) -> usize {
        self.export.as_ref().map_or(2, StepExport::remaining)
    }
}

fn export_step(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    Ok(Box::new(StepText { shape: read_geometry(input, "geometry")?, export: None }))
}

enum Encoding {
    Stl { writer: BinaryStlWriter, bytes: Vec<u8> },
    Obj { writer: ObjTextWriter, document: String },
    Dwg,
    Base64 { channel: &'static str, bytes: Vec<u8>, encoded: String },
}

enum Meshing {
    Planned,
    Tessellating(SteppedMeshExport),
    Encoding(MeshData),
}

struct MeshText {
    shape: GeometryHandle,
    deflection: f64,
    meshing: Meshing,
    encoding: Encoding,
}

impl Stages for MeshText {
    fn step(&mut self, kernel: &mut Brep, _: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        if let Encoding::Base64 { channel, bytes, encoded } = &mut self.encoding {
            let done = encoded.len() / 4 * 3;
            let end = bytes.len().min(done + BASE64_BYTES);
            encoded.push_str(&encode_base64(&bytes[done..end]));
            return Ok((end == bytes.len()).then(|| object([(*channel, text(std::mem::take(encoded)))])));
        }
        let mesh = match &mut self.meshing {
            Meshing::Planned => {
                self.meshing = Meshing::Tessellating(kernel.plan_mesh_tessellation(std::slice::from_ref(&self.shape), self.deflection).map_err(|error| map_kernel_error(&error))?);
                return Ok(None);
            }
            Meshing::Tessellating(export) => {
                if let Some(mesh) = kernel.step_mesh_tessellation(export).map_err(|error| map_kernel_error(&error))? {
                    self.meshing = Meshing::Encoding(mesh);
                }
                return Ok(None);
            }
            Meshing::Encoding(mesh) => mesh,
        };
        match &mut self.encoding {
            Encoding::Stl { writer, bytes } => {
                if mesh.indices.len() < 3 {
                    return Err(map_kernel_error(&semio_framework_3d_brep_engine::BrepError::Operation("invalid input: mesh has no triangles".into())));
                }
                if writer.step(mesh, bytes, RECORDS) {
                    let bytes = std::mem::take(bytes);
                    self.encoding = Encoding::Base64 { channel: "stl", bytes, encoded: String::new() };
                }
                Ok(None)
            }
            Encoding::Obj { writer, document } => Ok(writer.step(mesh, "mesh", document, RECORDS).then(|| object([("obj", text(std::mem::take(document)))]))),
            Encoding::Dwg => {
                let bytes = semio_s_artifact_stdio_semio_brep_export::dwg::encode(mesh).map_err(|error| map_kernel_error(&error))?;
                self.encoding = Encoding::Base64 { channel: "dwg", bytes, encoded: String::new() };
                Ok(None)
            }
            Encoding::Base64 { .. } => unreachable!("handled above"),
        }
    }

    fn remaining(&self) -> usize {
        match (&self.encoding, &self.meshing) {
            (Encoding::Base64 { bytes, encoded, .. }, _) => bytes.len().saturating_sub(encoded.len() / 4 * 3) / BASE64_BYTES + 1,
            (_, Meshing::Planned) => 3,
            (_, Meshing::Tessellating(export)) => export.remaining() + 2,
            (_, Meshing::Encoding(mesh)) => mesh.indices.len() / 3 / RECORDS + 2,
        }
    }
}

fn mesh_text(input: &Dictionary, encoding: Encoding) -> Result<Box<dyn Stages>, EvalError> {
    let shape = read_geometry(input, "geometry")?;
    let deflection = read_channel_number(input, "deflection")?;
    Ok(Box::new(MeshText { shape, deflection, meshing: Meshing::Planned, encoding }))
}

fn export_stl(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    mesh_text(input, Encoding::Stl { writer: BinaryStlWriter::default(), bytes: Vec::new() })
}

fn export_obj(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    mesh_text(input, Encoding::Obj { writer: ObjTextWriter::default(), document: String::new() })
}

fn export_dwg(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    mesh_text(input, Encoding::Dwg)
}

struct StepShape {
    data: String,
    import: StepSolidImport,
}

impl Stages for StepShape {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        let Some((handle, adjustments)) = self.import.step(kernel, &self.data).map_err(|error| map_kernel_error(&error))? else { return Ok(None) };
        let notices: Vec<_> = adjustments.iter().map(|adjustment| adjustment.notice()).collect();
        Ok(Some(noticed(object([("geometry", ledger.publish(kernel, handle)?)]), &notices)))
    }

    fn remaining(&self) -> usize {
        self.import.remaining()
    }
}

fn import_step(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    Ok(Box::new(StepShape { data: read_text(input, "data")?, import: StepSolidImport::default() }))
}

enum MeshSource {
    Stl(Vec<u8>),
    Obj(String),
    Dwg(Vec<u8>),
}

struct MeshShape {
    tolerance: f64,
    source: Option<MeshSource>,
    import: Option<SteppedMeshImport>,
}

impl Stages for MeshShape {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        if let Some(source) = self.source.take() {
            let import = match source {
                MeshSource::Stl(data) => SteppedMeshImport::stl(data, self.tolerance),
                MeshSource::Obj(data) => Ok(SteppedMeshImport::obj(data, self.tolerance)),
                MeshSource::Dwg(data) => semio_s_artifact_stdio_semio_brep_import::dwg::decode(&data).map(|mesh| SteppedMeshImport::mesh(&mesh, self.tolerance)),
            };
            self.import = Some(import.map_err(|error| map_kernel_error(&error))?);
            return Ok(None);
        }
        let import = self.import.as_mut().ok_or_else(|| EvalError::InvalidInput("the computation could not be prepared".into()))?;
        let Some(handle) = import.step(kernel).map_err(|error| map_kernel_error(&error))? else { return Ok(None) };
        Ok(Some(object([("geometry", ledger.publish(kernel, handle)?)])))
    }

    fn remaining(&self) -> usize {
        2
    }
}

fn mesh_shape(input: &Dictionary, source: MeshSource) -> Result<Box<dyn Stages>, EvalError> {
    Ok(Box::new(MeshShape { tolerance: read_channel_number(input, "tolerance")?, source: Some(source), import: None }))
}

fn import_stl(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let data = decode_base64(&read_text(input, "data")?)?;
    mesh_shape(input, MeshSource::Stl(data))
}

fn import_obj(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let data = read_text(input, "data")?;
    mesh_shape(input, MeshSource::Obj(data))
}

fn import_dwg(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let data = decode_base64(&read_text(input, "data")?)?;
    mesh_shape(input, MeshSource::Dwg(data))
}
