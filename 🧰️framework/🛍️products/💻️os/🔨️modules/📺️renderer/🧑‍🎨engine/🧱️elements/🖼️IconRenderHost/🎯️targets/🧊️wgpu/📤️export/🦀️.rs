//! 📤️ Request-owned icon export operations and the icon render request model they are built from.

extern crate infinite_canvas as infinite_world;
extern crate semio_renderer_wgpu_asset_authority as asset_authority;
extern crate semio_renderer_wgpu_contracts as element_contracts;
pub use semio_renderer_wgpu_host_base::mesh_assets;

#[path = "../../../../🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/📐️request/🦀️.rs"]
pub mod request;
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
#[path = "🎬️scene/🦀️.rs"]
mod scene;
#[path = "📐️svg/🦀️.rs"]
mod svg;
#[cfg(not(target_os = "wasi"))]
#[path = "🖼️preview/🦀️.rs"]
pub mod preview;
pub use gpu::{IconGpuPngExport, IconGpuPngRejected};
pub use scene::{IconExportFormat, IconExportPreparedScene, IconExportScenePreparation, IconExportSceneRejected};
pub use scene::close_prepared;
pub use svg::{IconSvgExport, IconSvgModel, IconSvgParts, IconSvgRejected};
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
