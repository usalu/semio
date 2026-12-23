//! 🚚️ Mesh exchange one bounded turn at a time: tessellation of solids face by face, and triangle import into a private
//! session that reaches the live one only once it is complete, so that dropping a job leaves nothing behind.

use super::*;
use semio_framework_3d_brep_mesh_io::{mesh_from_mesh_data, mesh_to_mesh_data, triangle_mesh_from_transfer, TriangleMesh, TriangleRead};
use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationStep};
use semio_framework_mesh_engine::MeshData;

const IMPORT_RECORDS: usize = 1024;
const IMPORT_UNITS: usize = 1024;

/// 📤️ The tessellation of an export, one face or edge per turn.
pub struct SteppedMeshExport {
    solids: Vec<SolidId>,
    job: TessellationJob,
}

impl SteppedMeshExport {
    /// 📈️ Tessellation units still known to be ahead.
    pub fn remaining(&self) -> usize {
        let progress = self.job.progress();
        progress.units_total.saturating_sub(progress.units_done) + 1
    }
}

enum Source {
    Read(TriangleRead),
    Mesh(Option<TriangleMesh>),
    Build(Box<MeshImportCursor>),
}

/// 📥️ One mesh import: read the records, build the topology, then publish.
pub struct SteppedMeshImport {
    staging: BrepSession,
    tolerance: f64,
    source: Source,
}

impl SteppedMeshImport {
    fn over(source: Source, tolerance: f64) -> Self {
        Self { staging: BrepSession::new(), tolerance, source }
    }

    /// 🔺️ Imports binary or ASCII STL.
    pub fn stl(data: Vec<u8>, tolerance: f64) -> Result<Self, BrepError> {
        Ok(Self::over(Source::Read(TriangleRead::stl(data).map_err(|error| map_err(&error))?), tolerance))
    }

    /// 🔤️ Imports OBJ text.
    pub fn obj(text: String, tolerance: f64) -> Self {
        Self::over(Source::Read(TriangleRead::obj(text)), tolerance)
    }

    /// 🕸️ Imports a mesh a format codec already decoded.
    pub fn mesh(mesh: &MeshData, tolerance: f64) -> Self {
        Self::over(Source::Mesh(Some(mesh_from_mesh_data(mesh))), tolerance)
    }

    /// 👣️ Advances by one bounded turn; answers the handle in `kernel` once.
    pub fn step(&mut self, kernel: &mut BrepSession) -> Result<Option<GeometryHandle>, BrepError> {
        let mesh = match &mut self.source {
            Source::Read(read) => read.step(IMPORT_RECORDS).map_err(|error| map_err(&error))?,
            Source::Mesh(mesh) => mesh.take(),
            Source::Build(cursor) => {
                return match self.staging.step_mesh_import_sync(cursor, IMPORT_UNITS)? {
                    Some(handle) => kernel.import_shape(&self.staging.export_shape(&handle)?).map(Some),
                    None => Ok(None),
                };
            }
        };
        if let Some(mesh) = mesh {
            let cursor = MeshImportCursor::from_triangle_mesh(mesh, self.tolerance).map_err(|error| map_err(&error))?;
            self.source = Source::Build(Box::new(cursor));
        }
        Ok(None)
    }
}

impl BrepSession {
    /// 🧊️ Prepares the stepped tessellation behind an export of every solid in `shapes`.
    pub fn plan_mesh_tessellation(&self, shapes: &[GeometryHandle], deflection: f64) -> Result<SteppedMeshExport, BrepError> {
        let solids = self.export_solids(shapes)?;
        if solids.is_empty() {
            return Err(map_err(&KernelError::InvalidInput("nothing to export / nichts zu exportieren".into())));
        }
        Ok(SteppedMeshExport { solids, job: TessellationJob::new(deflection) })
    }

    /// 👣️ Tessellates one more face or edge; answers the mesh once.
    pub fn step_mesh_tessellation(&self, export: &mut SteppedMeshExport) -> Result<Option<MeshData>, BrepError> {
        match export.job.step(&self.native.body, TessellationInput::Solids(&export.solids), 1).map_err(|error| map_err(&error))? {
            TessellationStep::Working(_) => Ok(None),
            TessellationStep::Cancelled(_) => Err(map_err(&KernelError::InvalidInput("tessellation cancelled".into()))),
            TessellationStep::Done(_) => {
                let (transfer, _) = export.job.take_mesh().ok_or_else(|| map_err(&KernelError::InvalidInput("tessellation produced no mesh".into())))?;
                Ok(Some(mesh_to_mesh_data(&triangle_mesh_from_transfer(&transfer))))
            }
        }
    }
}
