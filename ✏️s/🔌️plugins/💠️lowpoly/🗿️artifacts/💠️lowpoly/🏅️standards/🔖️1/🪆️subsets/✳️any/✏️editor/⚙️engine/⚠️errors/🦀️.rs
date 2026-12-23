//! ⚠️ Lowpoly engine errors: the `LowpolyCoreError` vocabulary of the mesh-editing compute session, re-exported by the engine root.
//! See [`std::error::Error`] and [`std::fmt::Display`] for the implemented traits.

use semio_framework_3d::mesh::MeshKernelError;
use semio_plugin::Fault;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;

//#region ⚠️ Errors
/// ⚠️ `LowpolyDocument` compute-session and mesh-mutation / compute-session failure.
#[derive(Debug)]
pub enum LowpolyCoreError {
    Mesh(MeshKernelError),
    Paint(semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintTextureError),
    Managed(semio_framework_value::ValueError),
    UnknownPrimitive(String),
    LayerIndexOutOfRange,
    NoActiveObject,
    MeshMissing,
    ObjectNotFound,
    Encode(String),
    SelectionStale(u32),
    /// 🕸️ An object carries no managed mesh state, so no compute session can edit it.
    StaleMeshWorkspace(String),
}

impl std::fmt::Display for LowpolyCoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Paint(error) => write!(formatter,"{error}"),
            Self::Mesh(error) => write!(formatter, "{error}"),
            Self::Managed(error)=>write!(formatter,"{error}"),
            Self::UnknownPrimitive(primitive) => write!(formatter, "unknown primitive: {primitive}"),
            Self::LayerIndexOutOfRange => formatter.write_str("layer index out of range"),
            Self::NoActiveObject => formatter.write_str("no active object"),
            Self::MeshMissing => formatter.write_str("mesh missing"),
            Self::ObjectNotFound => formatter.write_str("object not found"),
            Self::SelectionStale(id) => write!(formatter, "selected component {id} no longer exists"),
            Self::Encode(cause) => write!(formatter, "encoding failed: {cause}"),
            Self::StaleMeshWorkspace(object) => write!(formatter, "managed mesh state missing for object {object}"),
        }
    }
}

impl std::error::Error for LowpolyCoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Mesh(error) => std::error::Error::source(error),
            _ => None,
        }
    }
}

impl From<MeshKernelError> for LowpolyCoreError {
    fn from(error: MeshKernelError) -> Self {
        Self::Mesh(error)
    }
}
impl LowpolyCoreError {
    /// 🧯️ The localised refusal this failure is shown as; the technical cause travels in the message.
    pub fn kind(&self) -> LowpolyFaultKind {
        match self {
            Self::Paint(_) => LowpolyFaultKind::InvalidTexture,
            Self::Mesh(_) => LowpolyFaultKind::OperationRefused,
            Self::Managed(_) => LowpolyFaultKind::MeshInvalid,
            Self::UnknownPrimitive(_) => LowpolyFaultKind::PrimitiveUnknown,
            Self::LayerIndexOutOfRange => LowpolyFaultKind::LayerMissing,
            Self::NoActiveObject => LowpolyFaultKind::ObjectNoneActive,
            Self::MeshMissing | Self::StaleMeshWorkspace(_) => LowpolyFaultKind::MeshMissing,
            Self::ObjectNotFound => LowpolyFaultKind::ObjectMissing,
            Self::Encode(_) => LowpolyFaultKind::ExportFailed,
            Self::SelectionStale(_) => LowpolyFaultKind::SelectionStale,
        }
    }

    pub fn fault(&self) -> Fault {
        self.kind().fault(self.to_string())
    }
}

impl From<LowpolyCoreError> for Fault {
    fn from(error: LowpolyCoreError) -> Self {
        error.fault()
    }
}
//#endregion ⚠️ Errors

impl From<semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintTextureError> for LowpolyCoreError{fn from(error:semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintTextureError)->Self{Self::Paint(error)}}
