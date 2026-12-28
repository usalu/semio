//! 🧬️ schema leaf
use schema::ArtifactSchema;
pub use crate::selection::RasterPixelSelection;
pub use crate::config::RasterImageGrid;
pub use crate::config::RasterViewAids;
pub use crate::config::RasterSizeOptions;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.raster.raster.config")]
pub struct RasterConfig {
    #[state(config)]
    pub brush_size: f64,
    #[state(config)]
    pub brush_opacity: f64,
    #[state(config)]
    pub brush_color: String,
    #[state(config)]
    pub secondary_color: String,
    #[state(config)]
    pub recent_colors: String,
    #[state(config)]
    pub copied_layer_style: String,
    #[state(config)]
    pub brush_hardness: f64,
    #[state(config)]
    pub paint_target:String,
    #[state(config)]
    pub mask_value:u32,
    #[state(config)]
    pub fill_tolerance:u32,
    #[state(config)]
    pub selection_radius:u32,
    #[state(config)]
    pub filter_kind:String,
    #[state(config)]
    pub filter_params:semio_framework_value::DslValue,
    #[state(config)]
    pub image_grid:RasterImageGrid,
    #[state(config)]
    pub pixel_selection:Option<RasterPixelSelection>,
    #[state(config)]
    pub view_aids:RasterViewAids,
    #[state(config)]
    pub size_options:RasterSizeOptions,
    #[state(config)]
    pub paint_tools:crate::config::RasterPaintTools,
}

//region 📎 App-schema descriptor
/// 📎 `s.raster.raster`'s config+presence schema descriptor — returned, not self-registered;
/// `ArtifactEditor::app_schema` (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W1c) hands it to
/// `register_document_app` for registration.
pub fn app_schema_descriptor() -> ::semio_framework_schema_registry::AppSchemaDescriptor {
    ::semio_framework_schema_registry::AppSchemaDescriptor {
        id: "s.raster.raster",
        config: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
        presence: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../../👥️presence/🧬️schema/🦀️.rs"),
            typescript: include_str!("../../👥️presence/🧬️schema/🟦️.ts"),
            graphql: include_str!("../../👥️presence/🧬️schema/🔗️.graphql"),
            json_schema: include_str!("../../👥️presence/🧬️schema/🔣️.json"),
            proto: include_str!("../../👥️presence/🧬️schema/🛰️.proto"),
        },
    }
}
//endregion 📎 App-schema descriptor
