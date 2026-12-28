//! 🌍️ GIS composition of independently owned map and terrain artifacts.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
#[path = "📇️native-codecs/🦀️.rs"]
pub mod native_codecs;
#[path = "💡️inference/🦀️.rs"]
pub mod inference;

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, HostMediaHandlerDeclaration, Plugin, PluginApp};
use semio_plugin::PluginBuilder;

//#region ✏️Editor
/// ✏️ Surface re-export so bundling crates (🎪️demonstrator) can name `gis::editor::gis2d::…`
/// exactly as they name `cad::editor::cad::…` — same shape as 📐️cad/🏭️process/🪵️sourcing.
pub mod editor {
    pub use semio_s_artifact_gis_gismap::editor::*;
}
//#endregion ✏️Editor

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for both GIS artifact surfaces; each app is instantiated once in its own crate.
    pub enum GisApps: PluginApp {
        Gis2dEditor(semio_hub_gis_gismap_editor::GisMapEditorApp),
        GisMapViewer(semio_hub_gis_gismap_viewer::GisMapViewerApp),
        Gis3dEditor(semio_hub_gis_gisterrain_editor::GisTerrainEditorApp),
        GisTerrainViewer(semio_hub_gis_gisterrain_viewer::GisTerrainViewerApp),
    }
}
//#endregion 🗃️Apps

/// 🔌️ Composes map and terrain editors, viewers and native media capabilities.
pub fn plugin() -> Result<Plugin<GisApps>, PluginAssemblyError> {
    for edges in [semio_s_artifact_gis_gismap::hubs::entries(), semio_s_artifact_gis_gisterrain::hubs::entries()] {
        semio_os_kernel::io::io_mechanism::io_register(edges).map_err(|error| PluginAssemblyError::new("plugin-assembly.hub-edges", error.to_string()))?;
    }
    let dependency = semio_hub_stdio_catalog_definition::native_artifact_catalog_dependency()?;
    let catalog = semio_hub_stdio_catalog_definition::native_artifact_catalog_contribution()?;
    PluginBuilder::<_, GisApps>::new("gis")
        .label(semio_plugin::LocalizedLabel::native("GIS", "GIS"))
        .version("0.1.0")
        .package_id("semio:gis")
        .tags(["3d-artifacts"])
        .depends_on_demand(dependency.plugin_id, dependency.version)
        .contributes_topic(catalog)
        .contributes_topic(TopicContribution::new(protocol::os_directory::client::DOCUMENT_HTTP_PORT_TOPIC, semio_framework_value_intrinsic::ToValue::to_value(&semio_s_artifact_gis_gismap::inference_client::declaration())))
        .artifact_kind(semio_s_artifact_gis_gismap::artifact_kind())
        .artifact_kind(semio_s_artifact_gis_gisterrain::artifact_kind())
        .artifact(semio_s_artifact_gis_gismap_pdf_export::declaration().map_err(PluginAssemblyError::definition)?)
        .artifact(semio_s_artifact_gis_gisterrain::declaration().map_err(PluginAssemblyError::definition)?)
        .host_media_handler(HostMediaHandlerDeclaration::two_d_svg_export(
            "s.gis.host-media.two-d-svg",
            semio_s_artifact_gis_gismap::artifact_kind(),
            semio_s_artifact_gis_gismap::GIS_MAP_SCHEMA,
            "gis2d",
            semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::gis2d_document_json_to_svg,
        )?)
        .registered::<semio_hub_gis_gismap_editor_registration::GisMapEditorCreate>(semio_hub_gis_gismap_editor_registration::registration())
        .editor_mutation_roster::<semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp>()
        .registered::<semio_hub_gis_gismap_viewer_registration::GisMapViewerCreate>(semio_hub_gis_gismap_viewer_registration::registration())
        .viewer_mutation_roster::<semio_s_artifact_gis_gismap::viewer::gismap::GisMapViewer>()
        .registered::<semio_hub_gis_gisterrain_editor_registration::GisTerrainEditorCreate>(semio_hub_gis_gisterrain_editor_registration::registration())
        .editor_mutation_roster::<semio_s_artifact_gis_gisterrain::editor::gis3d::Gis3dPlayApp>()
        .registered::<semio_hub_gis_gisterrain_viewer_registration::GisTerrainViewerCreate>(semio_hub_gis_gisterrain_viewer_registration::registration())
        .viewer_mutation_roster::<semio_s_artifact_gis_gisterrain::viewer::gisterrain::GisTerrainViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_gis_gismap::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_gis_gisterrain::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist gis2d map feature edits to the open gismap document and gis3d terrain edits to the open gisterrain document".into(), optional: false })
        .requests(CapabilityRequest { id: CapabilityId("shell.navigate".into()), scope: "plugin".into(), reason: "the `shell` command opens an external basemap/attribution URL (Effect::OpenExternalUrl)".into(), optional: false })
        .try_build()
}

//#region 🧪️SurfaceTests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️SurfaceTests

