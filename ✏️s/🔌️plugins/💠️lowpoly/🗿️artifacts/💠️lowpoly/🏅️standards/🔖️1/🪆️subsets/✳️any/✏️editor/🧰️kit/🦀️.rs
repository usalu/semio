//! 🧰️ lowpoly editor kit: identifiers, the dispatch context and the ui-value and helper plumbing every command, mode
//! and panel builds on.

extern crate semio_os_kernel as store;

#[path = "🎥️framing/🦀️.rs"]
pub mod framing;
#[path = "🧭️gumball/🦀️.rs"]
pub mod gumball;
#[path = "🎛️operation/🦀️.rs"]
pub mod operation;
#[path = "🧊️primitive/🦀️.rs"]
pub mod primitive;
#[path = "🏃️running/🦀️.rs"]
pub mod running;

use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LOWPOLY_DOCUMENT_SCHEMA, snapshot::LowpolySnapshot};
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::terminology::LowpolyLabels, LowpolyView, utility_param_f64};
use semio_plugin::{ActionDescriptor, WindowEngagement, WindowEngagementInput, WindowEngagementOption, WindowEngagementPossible, WindowEngagementStatus, WindowMeasure, MeasureSelectItem};
use semio_ui_locale::LabelText;
use pack::snapshot::ArtifactPack;

//#region 🔖️Constants
/// 🪪️ The editor address derives once from the owned dialect and surface role.
pub fn lowpoly_controller_id() -> &'static str {
    static ID: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| semio_framework::surface_app_id(&semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT.into(), semio_plugin::AppRole::Editor));
    ID.as_str()
}
/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`🛠️options/*`, `📌️panels/*`, window/engagement builders) builds its `on_change`/item actions with.
pub fn lowpoly_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(lowpoly_controller_id()).action(action, args)
}
/// 🪟️ Bridges window chrome, which still carries the retained WGPU action descriptor.
pub fn lowpoly_window_action(action: &str, args: Option<semio_framework::DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: lowpoly_controller_id().into(), action: action.into(), args }
}
/// 🏷️ Admits resolved Lowpoly text into the semantic UI contract.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "lowpoly UI label admission failed"))
}
/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}
/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}
/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}
/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}
/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}
//#endregion 🔖️Constants
//#region 🔖️SharedMeasures

/// 🧮️ Shared leaf builder for one utility-param slider — used by the `🧲️snap` option and by
/// `paint_utility_params_group` below.
#[allow(clippy::too_many_arguments, reason = "one WindowMeasure::Slider literal per call site; a params struct would only move the same 8 fields around for this single builder")]
pub fn utility_param_slider(id: &str, label: LabelText, key: &str, params: &serde_json::Value, default: f64, min: f64, max: f64, step: f64) -> WindowMeasure {
    WindowMeasure::Slider {
        id: format!("lowpoly-measure-{id}"),
        label: Some(label.into()),
        value: utility_param_f64(params, key, default),
        min,
        max,
        step: Some(step),
        ready: None,
        loading: None,
        disabled: None,
        on_change: lowpoly_window_action("setUtilityParam", Some(semio_framework_value::DslValue::object([("key".to_string(), semio_framework_value::DslValue::String(key.to_string()))]))),
        waiting: None,
    }
}
/// 🖌️ Utility Options for a stamping paint utility (`brush`/`eraser`) — the live brush size/opacity/
/// hardness sliders, tagged `active_utility_id: Some(utility)` so `partition_window_measures` surfaces
/// them in the Utility Options rail only while that exact utility is active. Both utilities stamp
/// through the same `stamp_brush` path, so they share an identical param set.
pub fn paint_utility_params_group(utility: &str, params: &serde_json::Value, labels: &LowpolyLabels) -> WindowMeasure {
    let slider = |suffix: &str, label: LabelText, key: &str, default: f64, min: f64, max: f64, step: f64| WindowMeasure::Slider {
        id: format!("lowpoly-measure-{utility}-{suffix}"),
        label: Some(label.into()),
        value: utility_param_f64(params, key, default),
        min,
        max,
        step: Some(step),
        ready: None,
        loading: None,
        disabled: None,
        on_change: lowpoly_window_action("setUtilityParam", Some(semio_framework_value::DslValue::object([("key".to_string(), semio_framework_value::DslValue::String(key.to_string()))]))),
        waiting: None,
    };
    WindowMeasure::Group {
        id: format!("lowpoly-measure-paint-params-{utility}"),
        label: labels.brush_group.into(),
        default_open: Some(true),
        active_utility_id: Some(utility.into()),
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children: vec![
            slider("size", labels.brush_size, "brushSize", 16.0, 1.0, 128.0, 1.0),
            slider("opacity", labels.brush_opacity, "brushOpacity", 1.0, 0.0, 1.0, 0.05),
            slider("hardness", labels.brush_hardness, "brushHardness", 0.5, 0.0, 1.0, 0.05),
            slider("spacing", labels.brush_spacing, "brushSpacing", 0.1, 0.02, 1.0, 0.02),
            WindowMeasure::Toggle {
                id: format!("lowpoly-measure-{utility}-square"),
                icon_id: "square".into(),
                label: Some(labels.brush_square.into()),
                pressed: params.get("brushSquare").and_then(serde_json::Value::as_bool).unwrap_or(false),
                text: None,
                on_change: lowpoly_window_action("setUtilityParam", Some(semio_framework_value::DslValue::object([("key".to_string(), semio_framework_value::DslValue::String("brushSquare".to_string()))]))),
            },
        ],
    }
}
/// 🪣️ Utility Options of the fill: what one click fills and, for the connected colour, how far a colour may differ.
pub fn fill_utility_params_group(params: &serde_json::Value, labels: &LowpolyLabels) -> WindowMeasure {
    let change = |key: &str| lowpoly_window_action("setUtilityParam", Some(semio_framework_value::DslValue::object([("key".to_string(), semio_framework_value::DslValue::String(key.to_string()))])));
    let item = |value: &str, label: LabelText| MeasureSelectItem { id: format!("lowpoly-measure-fill-scope-{value}"), value: value.into(), label: label.into() };
    WindowMeasure::Group {
        id: "lowpoly-measure-paint-params-fill".into(),
        label: labels.fill_group.into(),
        default_open: Some(true),
        active_utility_id: Some("fill".into()),
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children: vec![
            WindowMeasure::Select {
                id: "lowpoly-measure-fill-scope".into(),
                label: Some(labels.fill_scope.into()),
                value: params.get("fillScope").and_then(serde_json::Value::as_str).unwrap_or("color").into(),
                items: vec![item("color", labels.fill_scope_color), item("face", labels.fill_scope_face), item("island", labels.fill_scope_island), item("object", labels.fill_scope_object)],
                on_change: change("fillScope"),
            },
            WindowMeasure::Slider {
                id: "lowpoly-measure-fill-tolerance".into(),
                label: Some(labels.fill_tolerance.into()),
                value: utility_param_f64(params, "fillTolerance", 0.0),
                min: 0.0,
                max: 255.0,
                step: Some(1.0),
                ready: None,
                loading: None,
                disabled: None,
                on_change: change("fillTolerance"),
                waiting: None,
            },
        ],
    }
}
//#endregion 🔖️SharedMeasures
//#region 🔖️ResetDocument
/// 🌱️ Builds a `Effect::LoadDocument` that swaps the live document to `scene` OUTSIDE undo
/// history — the sanctioned non-mutation path for a whole-document replace (mesh import, file
/// open, dev fixture load). Per `📓️taxonomy.md`, whole-document replace is banned outright with NO
/// replacement mutation: whole-document replace is not expressible as an in-history `Mutation` at
/// all. Every former "replace the whole document" gesture in this package (`import_media`'s
/// `"mesh:in"`/`"artifact:in"` above, `commands::document::{set_snapshot_json,replace_snapshot_json}`)
/// builds this effect instead of an `Emit::mutations([...])`. The spr is a fresh, edit-free op-log
/// (`store::os_store::text_format::empty_document_spr`, the `🏗️fem`/process3d shape) — never a live `ArtifactEnvelope`
/// minted just to print it: such an envelope owns a bounded retirement authority, and dropping it at
/// the end of this function trapped the guest (`artifact envelope terminal shell reached Drop before
/// its app-owned bounded retirement authority detached every nested owner`) on every mesh import and
/// `replaceSnapshotJson` (ticket 26/08/29/LOWPOLY-END-TO-END-COMMANDS-IO-AND-MUTATIONS, 2026-09-17).
pub fn reset_document_effect(scene: &LowpolySnapshot) -> semio_plugin::Effect {
    let pack = <LowpolySnapshot as ArtifactPack>::encode_pack(scene);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("lowpoly", LOWPOLY_DOCUMENT_SCHEMA));
    semio_plugin::Effect::LoadDocument { pack, spr }
}
//#endregion 🔖️ResetDocument
