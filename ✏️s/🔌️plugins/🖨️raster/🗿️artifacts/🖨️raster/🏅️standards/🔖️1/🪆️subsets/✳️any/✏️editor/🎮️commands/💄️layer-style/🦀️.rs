//! 💄️ Layer styles: one inspector member at a time, a whole effect from the keyboard, and copy, paste and clear of a whole style.
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_style, require_layer_edit, LayerStyle, LayerStyleFault, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle;

/// 🚫️ A refusal the fault notices localize.
fn refusal(code: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), code)
}

/// 🚫️ The notice of a refused member; each code is written here so the fault notices cover it.
fn style_refusal(fault: LayerStyleFault) -> Fault {
    refusal(match fault {
        LayerStyleFault::Color => "raster.style.color",
        LayerStyleFault::Opacity => "raster.style.opacity",
        LayerStyleFault::Offset => "raster.style.offset",
        LayerStyleFault::Blur => "raster.style.blur",
        LayerStyleFault::Width => "raster.style.width",
        LayerStyleFault::Member => "raster.style.member",
        LayerStyleFault::Value => "raster.style.value",
    })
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

/// 🧮️ The mutation that sets one member, `None` when the style already holds it, unless it is the leaf of a press, which
/// names its absolute value every time.
fn change(document: &RasterSnapshot, layer_id: &str, field: &str, value: &str, pressed: bool) -> Result<Option<RasterMutation>, Fault> {
    let current = layer_style(styleable(document, layer_id)?);
    let next = LayerStyle::edited(current, field, value).map_err(style_refusal)?;
    Ok((pressed || next.as_ref() != current).then(|| RasterMutation::ChangeLayerStyle(ChangeLayerStyle { layer_id: layer_id.into(), style: next })))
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
    layer_ids.iter().filter_map(|id| change(document, id, field, value, false).transpose()).collect()
}

/// 🔁️ The mutations that give every one of the layers `style`, skipping those that already have it.
fn restyle(document: &RasterSnapshot, layer_ids: &[String], style: Option<&LayerStyle>) -> Result<Vec<RasterMutation>, Fault> {
    if layer_ids.is_empty() {
        return Err(Fault::from("raster-layer-selection-required"));
    }
    let mut mutations = Vec::new();
    for id in layer_ids {
        if layer_style(styleable(document, id)?) != style {
            mutations.push(RasterMutation::ChangeLayerStyle(ChangeLayerStyle { layer_id: id.clone(), style: style.cloned() }));
        }
    }
    Ok(mutations)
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
        /// 🎚️ The press of a continuous control; its ticks preview, its release is the one edit.
        #[value(default)]
        pub gesture: Option<String>,
    }

    /// 💄️ Sets one member of one layer's style. A cancelled press names no value and changes nothing.
    pub fn handle(payload: &EditLayerStyle, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        if payload.value.is_empty() {
            return Ok(Emit::default());
        }
        Ok(Emit { artifact_mutations: super::change(doc.snapshot, &payload.layer_id, &payload.field, &payload.value, payload.gesture.is_some())?.into_iter().collect(), ..Default::default() })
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

pub mod copy_layer_style {
    use crate::config::{RasterConfig, RasterConfigMutation, SetCopiedLayerStyleEdit};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_model::{find_layer, layer_style};
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 📋️ The `copy-layer-style` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "copy-layer-style")]
    #[value(rename_all = "camelCase")]
    pub struct CopyLayerStyle {
        #[value(default)]
        pub layer_id: String,
    }

    /// 📋️ Keeps the style of one layer for pasting, on this device only.
    pub fn handle(payload: &CopyLayerStyle, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        let layer = find_layer(&doc.snapshot.layers, &payload.layer_id).ok_or_else(|| Fault::from("raster-layer-not-found"))?;
        let value = semio_framework_pack_json::to_json_string(layer_style(layer).ok_or_else(|| super::refusal("raster.style.nothing-to-copy"))?);
        Ok(if value == cfg.snapshot.copied_layer_style { Emit::default() } else { Emit::config(vec![RasterConfigMutation::SetCopiedLayerStyle(SetCopiedLayerStyleEdit { value })]) })
    }
}

pub mod paste_layer_style {
    use crate::config::{copied_layer_style, RasterConfig, RasterConfigMutation};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 📌️ The `paste-layer-style` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paste-layer-style")]
    #[value(rename_all = "camelCase")]
    pub struct PasteLayerStyle {
        #[value(default)]
        pub layer_ids: Vec<String>,
    }

    /// 📌️ Replaces the style of the selected layers with the copied one, as one undo step.
    pub fn handle(payload: &PasteLayerStyle, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        let style = copied_layer_style(&cfg.snapshot.copied_layer_style).ok_or_else(|| super::refusal("raster.style.clipboard-empty"))?;
        Ok(Emit { artifact_mutations: super::restyle(doc.snapshot, &payload.layer_ids, Some(&style))?, ..Default::default() })
    }
}

pub mod clear_layer_style {
    use crate::config::{RasterConfig, RasterConfigMutation};
    use semio_framework_value_derive::{FromValue, ToValue};
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;

    /// 🧽️ The `clear-layer-style` payload.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "clear-layer-style")]
    #[value(rename_all = "camelCase")]
    pub struct ClearLayerStyle {
        #[value(default)]
        pub layer_ids: Vec<String>,
    }

    /// 🧽️ Removes every effect from the selected layers, as one undo step.
    pub fn handle(payload: &ClearLayerStyle, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        Ok(Emit { artifact_mutations: super::restyle(doc.snapshot, &payload.layer_ids, None)?, ..Default::default() })
    }
}
