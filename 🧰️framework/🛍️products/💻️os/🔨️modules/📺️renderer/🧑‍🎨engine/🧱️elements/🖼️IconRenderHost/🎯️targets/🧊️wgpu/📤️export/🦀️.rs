//! 📤️ Request-owned icon export operations and the icon render request model they are built from.

extern crate infinite_canvas as infinite_world;
extern crate semio_renderer_wgpu_asset_authority as asset_authority;
extern crate semio_renderer_wgpu_contracts as element_contracts;
pub use semio_renderer_wgpu_host_base::mesh_assets;

pub use semio_renderer_wgpu_icon_export_vector::{request, IconExportFormat, IconSvgAssembly, IconSvgAssemblyBake, IconSvgAssemblyInput, IconSvgAssemblyPart, IconSvgAssemblyRejected, IconSvgExport, IconSvgModel, IconSvgParts, IconSvgRejected};
#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_icon_export_vector::{IconSvgCapRead, IconSvgCapTriangle, IconSvgFundedCap, IconSvgFundedSectionSurface, IconSvgFundedSectionProjection, IconSvgProjectedSectionFace, IconSvgProjectedSectionFaces, IconSvgSectionSurfaceOrigin, IconSvgSectionSurfaceRead, IconSvgSectionSurfaceTriangle, IconSvgContourEdge, IconSvgContourOccurrence, IconSvgContourPath, IconSvgContourPaths, IconSvgDepthHit, IconSvgDepthPolicy, IconSvgDepthStep, IconSvgFundedContourWeld, IconSvgFundedAssemblyMerge, IconSvgFundedSection, IconSvgSectionPiece, IconSvgSectionPieces, IconSvgSectionProvenance, IconSvgFundedDepth, IconSvgFundedProjection, IconSvgProjectedFace, IconSvgProjectedFaces, IconSvgProjectionCursor, IconSvgProjectionRead, IconSvgProjectionTriangle};
#[path = "📷️png/🦀️.rs"]
mod png;
#[path = "🖍️raster/🦀️.rs"]
mod raster;
pub use raster::IconRasterComposite;
#[path = "🧊️gpu/🦀️.rs"]
mod gpu;
#[path = "🎬️scene/📦️asset-source/🦀️.rs"]
mod asset_source;
pub use asset_source::IconExportAssetInput;
#[path = "🎬️scene/📦️asset-source/🧩️assembly.rs"]
mod assembly_source;
pub use assembly_source::{IconExportAssemblyFault, IconExportAssemblyLoad, IconExportAssemblyStep, IconExportAssemblyWork};
#[path = "🎬️scene/🦀️.rs"]
mod scene;
#[cfg(not(target_os = "wasi"))]
pub use semio_renderer_wgpu_icon_export_vector::preview;
pub use gpu::{IconGpuPngExport, IconGpuPngRejected};
pub use scene::{IconExportPreparedScene, IconExportScenePreparation, IconExportSceneRejected};
pub use scene::close_prepared;
pub use semio_renderer_wgpu_asset_authority::icon_export_asset as asset;

#[derive(Debug)]
pub enum IconExportFault {
    Message(String),
    World(infinite_world::world::WorldDynamicFault),
    Original(semio_framework_job::OriginalTurnFailure),
}

impl From<semio_framework_job::OriginalTurnFailure> for IconExportFault {
    fn from(value: semio_framework_job::OriginalTurnFailure) -> Self { Self::Original(value) }
}

impl From<String> for IconExportFault {
    fn from(value: String) -> Self { Self::Message(value) }
}

impl From<&str> for IconExportFault {
    fn from(value: &str) -> Self { Self::Message(value.to_owned()) }
}

impl std::fmt::Display for IconExportFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::Message(value) => formatter.write_str(value), Self::World(fault) => write!(formatter, "{fault:?}"), Self::Original(fault) => formatter.write_str(fault.primary.message()) }
    }
}
