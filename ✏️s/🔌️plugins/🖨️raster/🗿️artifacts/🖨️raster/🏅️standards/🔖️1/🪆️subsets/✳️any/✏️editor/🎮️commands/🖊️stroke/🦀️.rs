//! 🖊️ Stroke outline commands: `strokeSelection` paints the outline of the pixel selection, `strokeShape` outlines the
//! shape of a shape layer. Both take the foreground colour and the width, position and opacity of the session.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_framework_schema as schema;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "🧮️kernel/🦀️.rs"]
pub mod kernel;

use kernel::{StrokePosition, STROKE_WIDTH_MAXIMUM};
use semio_s_artifact_raster_raster_editor_session::config::RasterConfig;

/// 🎚️ The session's stroke options; opacity is in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrokeSettings {
    pub width: u32,
    pub position: StrokePosition,
    pub opacity: u32,
}

impl StrokeSettings {
    pub fn new(width: u32, position: &str, opacity: u32) -> Result<Self, &'static str> {
        let position = StrokePosition::from_name(position).ok_or("raster.outline.settings-invalid")?;
        if !(1..=STROKE_WIDTH_MAXIMUM).contains(&width) || !(1..=100).contains(&opacity) {
            return Err("raster.outline.settings-invalid");
        }
        Ok(Self { width, position, opacity })
    }

    pub fn from_config(config: &RasterConfig) -> Result<Self, &'static str> {
        Self::new(config.paint_tools.stroke_width, &config.paint_tools.stroke_position, config.paint_tools.stroke_opacity)
    }

    /// 🌫️ The opacity as a unit fraction.
    pub fn alpha(self) -> f64 {
        f64::from(self.opacity) / 100.0
    }

    /// 🎨️ `#rrggbbaa` of the foreground colour `#rrggbb` at the stroke opacity.
    pub fn content_color(self, color: &str) -> Result<String, &'static str> {
        let digits = color.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or("raster.content.color-invalid")?;
        Ok(format!("#{digits}{:02x}", (self.opacity * 255 + 50) / 100))
    }
}

/// 🖊️ `strokeSelection`: paints the outline of the pixel selection of one layer.
pub mod stroke_selection {
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 🖊️ The `stroke-selection` payload: the layer whose selection is stroked.
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "stroke-selection")]
    #[value(rename_all = "camelCase")]
    pub struct StrokeSelection {
        pub layer_id: String,
    }

    /// 🧵️ Stroking a selection is admitted only through the resumable stroke work.
    pub fn handle(_payload: &StrokeSelection, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Err(Fault::from("raster.stroke-selection-requires-retained-work"))
    }
}

/// 🔷️ `strokeShape`: outlines the shape of one shape layer.
pub mod stroke_shape {
    use super::StrokeSettings;
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_editor_content::edit_layer_content::EditLayerContent;
    use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 🔷️ The `stroke-shape` payload: the shape layer to outline.
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "stroke-shape")]
    #[value(rename_all = "camelCase")]
    pub struct StrokeShape {
        pub layer_id: String,
    }

    impl StrokeShape {
        /// 🧩️ The content edit this outline means: the shape's stroke takes colour, width and position; one history step.
        pub fn planned(&self, settings: StrokeSettings, color: &str) -> Result<EditLayerContent, &'static str> {
            Ok(EditLayerContent { layer_id: self.layer_id.clone(), stroke: Some(settings.content_color(color)?), stroke_width: Some(f64::from(settings.width)), stroke_position: Some(settings.position.name().into()), ..Default::default() })
        }
    }

    /// 🧵️ Outlining a shape is admitted only through the resumable content work.
    pub fn handle(_payload: &StrokeShape, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Err(Fault::from("raster.stroke-shape-requires-retained-work"))
    }
}

/// 📇️ `(id, [en, de] name, [en, de] description)` of the commands the app declares.
pub const RASTER_STROKE_COMMANDS: &[(&str, [&str; 2], [&str; 2])] = &[
    ("strokeSelection", ["Stroke Selection", "Auswahl nachziehen"], ["Paints the outline of the pixel selection with the foreground colour at the chosen width, position and opacity, as one undoable edit.", "Zieht den Umriss der Pixelauswahl mit der Vordergrundfarbe in der gewählten Breite, Lage und Deckkraft nach, als einen rückgängig machbaren Schritt."]),
    ("strokeShape", ["Stroke Shape", "Form nachziehen"], ["Outlines the shape of a shape layer with the foreground colour at the chosen width, position and opacity, as one undoable edit.", "Umrandet die Form einer Formebene mit der Vordergrundfarbe in der gewählten Breite, Lage und Deckkraft, als einen rückgängig machbaren Schritt."]),
];

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
