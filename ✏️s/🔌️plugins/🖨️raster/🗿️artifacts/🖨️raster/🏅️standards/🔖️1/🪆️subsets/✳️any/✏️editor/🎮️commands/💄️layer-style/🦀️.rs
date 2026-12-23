//! 💄️ Change the drop shadow and outline of layers: one inspector member at a time, or a whole effect from the keyboard.
use semio_framework_pixels_layer_style::LayerStyle;
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_style, require_layer_edit, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle;

/// 🚫️ A refusal the fault notices localize.
fn refusal(code: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code)
}

/// 🎯️ One unlocked layer that has a silhouette, so it can carry a style.
fn styleable<'a>(document: &'a RasterSnapshot, layer_id: &str) -> Result<&'a RasterLayerNode, Fault> {
    require_layer_edit(&document.layers, layer_id, false).map_err(Fault::from)?;
    let layer = find_layer(&document.layers, layer_id).ok_or_else(|| Fault::from("raster-layer-not-found"))?;
    if matches!(layer, RasterLayerNode::Adjustment { .. }) {
        return Err(refusal("raster.style.no-silhouette"));
    }
    Ok(layer)
}

/// 🧮️ The mutation that sets one member, `None` when the style already holds it.
fn change(document: &RasterSnapshot, layer_id: &str, field: &str, value: &str) -> Result<Option<RasterMutation>, Fault> {
    let current = layer_style(styleable(document, layer_id)?);
    let next = LayerStyle::edited(current, field, value).map_err(|fault| refusal(fault.code()))?;
    Ok((next.as_ref() != current).then(|| RasterMutation::ChangeLayerStyle(ChangeLayerStyle { layer_id: layer_id.into(), style: next })))
}

/// 🔀️ Switches one effect on for every selected layer when any lacks it, otherwise off for all, as one undo step.
fn toggle(document: &RasterSnapshot, layer_ids: &[String], field: &str, held: fn(&LayerStyle) -> bool) -> Result<Vec<RasterMutation>, Fault> {
    if layer_ids.is_empty() {
        return Err(Fault::from("raster-layer-selection-required"));
    }
    let mut on = false;
    for id in layer_ids {
        on |= !layer_style(styleable(document, id)?).is_some_and(held);
    }
    let value = if on { "true" } else { "false" };
    layer_ids.iter().filter_map(|id| change(document, id, field, value).transpose()).collect()
}

pub mod edit_layer_style {
    use crate::config::{RasterConfig, RasterConfigMutation};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 💄️ The `edit-layer-style` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "layer-style")]
    #[value(rename_all = "camelCase")]
    pub struct EditLayerStyle {
        pub layer_id: String,
        pub field: String,
        pub value: String,
    }

    /// 💄️ Sets one member of one layer's style.
    pub fn handle(payload: &EditLayerStyle, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(Emit { artifact_mutations: super::change(doc.snapshot, &payload.layer_id, &payload.field, &payload.value)?.into_iter().collect(), ..Default::default() })
    }
}

pub mod toggle_drop_shadow {
    use crate::config::{RasterConfig, RasterConfigMutation};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 🌑️ The `toggle-drop-shadow` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "drop-shadow")]
    #[value(rename_all = "camelCase")]
    pub struct ToggleDropShadow {
        #[value(default)]
        pub layer_ids: Vec<String>,
    }

    /// 🌑️ Switches the drop shadow of the selected layers.
    pub fn handle(payload: &ToggleDropShadow, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(Emit { artifact_mutations: super::toggle(doc.snapshot, &payload.layer_ids, "dropShadow", |style| style.drop_shadow.is_some())?, ..Default::default() })
    }
}

pub mod toggle_outline {
    use crate::config::{RasterConfig, RasterConfigMutation};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 🖊️ The `toggle-outline` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "outline")]
    #[value(rename_all = "camelCase")]
    pub struct ToggleOutline {
        #[value(default)]
        pub layer_ids: Vec<String>,
    }

    /// 🖊️ Switches the outline of the selected layers.
    pub fn handle(payload: &ToggleOutline, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(Emit { artifact_mutations: super::toggle(doc.snapshot, &payload.layer_ids, "outline", |style| style.outline.is_some())?, ..Default::default() })
    }
}
