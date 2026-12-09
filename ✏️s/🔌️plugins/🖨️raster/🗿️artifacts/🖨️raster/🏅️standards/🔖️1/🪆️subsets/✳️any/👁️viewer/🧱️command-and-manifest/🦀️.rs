//! 🎛️ Raster viewer command and manifest: the one view command and the viewer app definition.

use super::*;

//#region 🔖️Command
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerCamera { pub camera: semio_s_artifact_raster_raster_model::RasterCamera }

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerZoom { pub zoom: f64 }

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerViewport { pub width: f64, pub height: f64 }

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerRecenter { pub target_window_id: String, pub x: f64, pub y: f64 }

/// 🧭️ Read-only navigation commands carry only window configuration changes.
#[derive(Clone, Debug, PartialEq, Default, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum RasterViewCommand {
    #[default]
    Noop,
    Camera(ViewerCamera),
    Zoom(ViewerZoom),
    Viewport(ViewerViewport),
    Recenter(ViewerRecenter),
}

impl RasterViewCommand {
    pub fn command_id(&self) -> &'static str {
        match self { Self::Noop => "noop", Self::Camera(_) => "setCamera", Self::Zoom(_) => "setCameraZoom", Self::Viewport(_) => "setCompositeViewport", Self::Recenter(_) => "recenterComposite" }
    }
}

impl protocol::OpBinary for RasterViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = crate::navigation::jobs::IDS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(semio_framework_pack_json::to_json_string(self).into_bytes()) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "viewer command", offset: 0, detail: error.to_string() })?;
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "viewer command", offset: 0, detail: error.to_string() })
    }
}

//#region 🔖️Manifest
pub fn create_raster_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(RASTER_DIALECT)
        .document(["semio", "raster"])
        .icon_id("raster")
        .mode_def(view::definition())
        .default_mode_id(view::RASTER_VIEW_MODE_VIEW)
        .window_kind_def(composite::definition())
        .window_kind_def(navigator::definition())
        .default_layout(view::layout())
        .command(semio_plugin::CommandDefinition { in_palette: false, ..semio_plugin::CommandDefinition::bounded_catalog("recenterComposite", semio_ui_locale::LocalizedLabel::native("Recenter Image", "Bild zentrieren"), "view", semio_plugin::ActionKind::View) })
        .action_interactive_job("recenterComposite", semio_framework::InteractiveJobClassification::Migrated)
        .utility(semio_plugin::UtilityDefinition { category: Some(semio_plugin::UtilityCategory::Utilities), allows_actions_while_active: true, ..semio_plugin::UtilityDefinition::new("panCanvas", semio_ui_locale::LocalizedLabel::native("Pan", "Verschieben"), "hand") })
        .window_kind_utilities(composite::RASTER_VIEW_WINDOW_COMPOSITE, vec!["panCanvas".into()])
        .window_kind_utilities(navigator::RASTER_VIEW_WINDOW_NAVIGATOR, vec!["panCanvas".into()])
        .window_kind_initial_utility(composite::RASTER_VIEW_WINDOW_COMPOSITE, "panCanvas")
        .build_definition()
}
