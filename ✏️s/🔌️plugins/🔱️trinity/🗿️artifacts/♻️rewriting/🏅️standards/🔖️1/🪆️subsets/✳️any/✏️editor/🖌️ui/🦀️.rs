//! 🖌️ Rewriting editor UI helpers: action descriptors, admitted UI values and the controls and graph surfaces the windows share.

use crate::editor::rewriting::ids::*;
use crate::editor::rewriting::window_config;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as SemanticSurfaceKind;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, UiAssemblyResult, UiValue, WindowMeasure};
use semio_ui_contract::{HasStackLayout, InputKind, Trigger};

//#region 🖌️UiHelpers
pub fn rewriting_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(TRINITY_REWRITING_PLAY_CONTROLLER_ID).action(action, args)
}

/// 🪟️ Binds window chrome through its retained renderer action descriptor.
pub fn rewriting_window_action(action: &str, args: Option<semio_framework_pack_json::Value>) -> semio_plugin::ActionDescriptor {
    semio_plugin::ActionDescriptor { controller_id: TRINITY_REWRITING_PLAY_CONTROLLER_ID.into(), action: action.into(), args: args.map(|value| semio_framework_pack_json::to_dsl_value(&value)) }
}

/// 🚫️ The refusal of a value that exceeds its fixed UI bound.
pub fn capacity(what: &'static str) -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", what)
}

/// 🏷️ Admits resolved Rewriting text into the semantic UI contract, clipped to the label bound.
pub fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<semio_ui_contract::Label> {
    let text = value.as_ref();
    let mut end = text.len().min(240);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    loop {
        if let Ok(label) = semio_ui_contract::Label::try_from(&text[..end]) {
            return Ok(label);
        }
        if end == 0 {
            return Err(capacity("Rewriting UI label admission failed"));
        }
        end -= 1;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
    }
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(UiValue::Text).ok_or_else(|| capacity("fixed UI text admission failed"))
}

/// 🗺️ Admits one ordered map of text action arguments.
pub fn ui_args<'a>(values: impl IntoIterator<Item = (&'static str, &'a str)>) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| capacity("fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), ui_value_text(value)?).map_err(|_| capacity("fixed UI map entry admission failed"))?;
    }
    Ok(UiValue::Map(builder.finish()))
}

fn bound<B: HasBase>(builder: B, trigger: Trigger, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<B> {
    let args = (!args.is_empty()).then(|| ui_args(args.iter().copied())).transpose()?;
    let (action, args) = rewriting_action(action, args)?;
    match args {
        Some(args) => builder.try_on_with(trigger, action, args),
        None => builder.try_on(trigger, action),
    }
    .map_err(|_| capacity("action binding admission failed"))
}

/// 🔘️ A named button with an icon that dispatches `action`.
pub fn button(id: &str, label: &str, icon: &str, enabled: bool, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let builder = semio_ui_contract::button(ui_label(label)?).icon(semio_plugin::UiText::try_from_str(icon).ok_or_else(|| capacity("icon admission failed"))?).try_id(id).map_err(|_| capacity("button id admission failed"))?;
    let mut node = bound(builder, Trigger::Activate, action, args)?.try_build().map_err(|_| capacity("button admission failed"))?;
    node.disabled = !enabled;
    Ok(node)
}

/// 🔘️ A [`button`] that shows whether its choice is the current one.
pub fn choice(id: &str, label: &str, icon: &str, enabled: bool, current: bool, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let mut node = button(id, label, icon, enabled, action, args)?;
    node.style.highlighted = current;
    Ok(node)
}

/// 📻️ One option of a setting as a pressable button, so that assistive technology reads whether it is the current one.
pub fn option(id: &str, label: &str, icon: &str, current: bool, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let icon = semio_plugin::UiText::try_from_str(icon).ok_or_else(|| capacity("icon admission failed"))?;
    let builder = semio_ui_contract::toggle(current).icon(icon).text(ui_label(label)?).try_id(id).map_err(|_| capacity("option id admission failed"))?;
    let mut node = bound(builder, Trigger::Change, action, args)?.try_build().map_err(|_| capacity("option admission failed"))?;
    node.style.highlighted = current;
    Ok(node)
}

/// 🏷️ A control under its visible name.
pub fn labelled(id: &str, name: &str, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    semio_ui_contract::field(ui_label(name)?).try_id(id).map_err(|_| capacity("field id admission failed"))?.try_child(control).map_err(|_| capacity("field child admission failed"))?.try_build().map_err(|_| capacity("field admission failed"))
}

/// ⌨️ A single-line field that commits once, on blur or Enter; `args` travel with the typed value.
pub fn field(id: &str, label: &str, value: &str, kind: InputKind, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let text = |value: &str| semio_plugin::UiText::try_from_str(value).ok_or_else(|| capacity("field text admission failed"));
    let builder = semio_ui_contract::input(kind).value(text(value)?).commit(text("blur")?).placeholder(ui_label(label)?).try_label(label).map_err(|_| capacity("field label admission failed"))?.try_id(id).map_err(|_| capacity("field id admission failed"))?;
    bound(builder, Trigger::Commit, action, args)?.try_build().map_err(|_| capacity("field admission failed"))
}

/// 🔢️ A number control: dragging previews with `commit` false, releasing commits once.
pub fn stepper(id: &str, label: &str, value: f64, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let builder = semio_ui_contract::number_stepper(value).try_label(label).map_err(|_| capacity("stepper label admission failed"))?.try_id(id).map_err(|_| capacity("stepper id admission failed"))?;
    bound(builder, Trigger::Change, action, args)?.try_build().map_err(|_| capacity("stepper admission failed"))
}

/// 🔀️ A named switch that dispatches `action` with its new `pressed` state.
pub fn switch(id: &str, label: &str, on: bool, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let builder = semio_ui_contract::toggle(on).text(ui_label(label)?).try_id(id).map_err(|_| capacity("switch id admission failed"))?;
    bound(builder, Trigger::Change, action, args)?.try_build().map_err(|_| capacity("switch admission failed"))
}

/// 📃️ A line of text.
pub fn line(id: &str, value: &str) -> UiAssemblyResult<BuiltNode> {
    semio_ui_contract::text(ui_label(value)?).try_id(id).map_err(|_| capacity("text id admission failed"))?.try_build().map_err(|_| capacity("text admission failed"))
}

/// 🧱️ Stacks `children`, sideways when `sideways`; a full row continues on the next one.
pub fn stack(id: &str, sideways: bool, grow: bool, children: impl IntoIterator<Item = BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut builder = if sideways { semio_ui_contract::row().wrap(true) } else { semio_ui_contract::column() }.grow(grow).try_id(id).map_err(|_| capacity("stack id admission failed"))?;
    for child in children {
        builder = builder.try_child(child).map_err(|_| capacity("stack child admission failed"))?;
    }
    builder.try_build().map_err(|_| capacity("stack admission failed"))
}
//#endregion 🖌️UiHelpers

//#region 🔖️Render
/// 🪪️ The canvas a host names, by its surface id or as `window:<window instance>`; any other id comes back unchanged.
pub fn canvas_surface(id: &str) -> &str {
    let window = id.strip_prefix("window:").unwrap_or(id);
    [
        (TRINITY_REWRITING_PLAY_WINDOW_LHS, TRINITY_REWRITING_PLAY_SURFACE_LHS),
        (TRINITY_REWRITING_PLAY_WINDOW_RHS, TRINITY_REWRITING_PLAY_SURFACE_RHS),
        (TRINITY_REWRITING_PLAY_WINDOW_BEFORE, TRINITY_REWRITING_PLAY_SURFACE_BEFORE),
        (TRINITY_REWRITING_PLAY_WINDOW_AFTER, TRINITY_REWRITING_PLAY_SURFACE_AFTER),
    ]
    .into_iter()
    .find(|(kind, _)| window.starts_with(kind))
    .map_or(id, |(_, surface)| surface)
}

/// 🔍️ The level of detail option of one graph window.
pub fn rewriting_lod_json_for_window(cfg: &window_config::RewritingWindowConfig) -> String {
    let mode = cfg.lod_mode.as_str();
    if mode == TRINITY_LOD_MODE_AUTOMATIC {
        semio_framework_pack_json::json!({ "automatic": true }).to_string()
    } else {
        semio_framework_pack_json::json!({ "automatic": false, "forcedLabel": mode }).to_string()
    }
}

/// 🔍️ The level of detail selector of one graph window.
pub fn trinity_rewriting_lod_measure(window_id: &str, current_mode: &str, locale: semio_ui_locale::Locale) -> WindowMeasure {
    let automatic = match locale {
        semio_ui_locale::Locale::En => "Automatic",
        semio_ui_locale::Locale::De => "Automatisch",
    };
    let mut items = vec![semio_plugin::MeasureSelectItem { id: TRINITY_LOD_MODE_AUTOMATIC.into(), value: TRINITY_LOD_MODE_AUTOMATIC.into(), label: automatic.into() }];
    let rows: Vec<semio_framework_pack_json::Value> = semio_framework_pack_json::parse(&semio_s_artifact_trinity_jack::editor::jack::lod::trinity_lod_scale_json(), semio_framework_pack_json::JsonMemberPolicy::Reject).ok().and_then(|value| value.as_array().map(|values| values.to_vec())).unwrap_or_default();
    items.extend(rows.into_iter().filter_map(|row| {
        let id = row.get("id")?.as_str()?.to_string();
        let name = row.get("name").and_then(|value| value.as_str()).unwrap_or(&id).to_string();
        Some(semio_plugin::MeasureSelectItem { id: id.clone(), value: id, label: name })
    }));
    WindowMeasure::Select { id: format!("{window_id}-lod"), label: Some("LOD".into()), value: current_mode.into(), items, on_change: rewriting_window_action("setLodMode", Some(semio_framework_pack_json::json!({ "windowId": window_id }))) }
}

/// 🕸️ What one graph canvas shows beside its nodes and edges.
#[derive(Default)]
pub struct Canvas {
    pub marks: Vec<semio_ui_scene::NodeGraphMark>,
    pub selection: Vec<String>,
    pub editable: bool,
    pub domain: &'static str,
    pub capabilities_json: Option<String>,
}

/// 🕸️ One node graph surface.
pub fn graph_surface(surface_id: &str, nodes: Vec<semio_plugin::NodeGraphNodeRecord>, edges: Vec<semio_plugin::NodeGraphEdgeRecord>, camera: (f64, f64, f64), cfg: &window_config::RewritingWindowConfig, canvas: Canvas, name: &str) -> UiAssemblyResult<BuiltNode> {
    let viewport = cfg.camera.as_ref().map_or(semio_os_kernel::Viewport2d { x: camera.0, y: camera.1, zoom: camera.2 }, |camera| semio_os_kernel::Viewport2d { x: camera.x, y: camera.y, zoom: camera.zoom });
    let interaction_domain = (!canvas.domain.is_empty()).then(|| semio_ui_scene::NodeGraphInteractionDomain {
        id: canvas.domain.into(),
        node_target_prefix: NODE_TARGET_PREFIX.into(),
        edge_target_prefix: EDGE_TARGET_PREFIX.into(),
        handle_target_prefix: PORT_TARGET_PREFIX.into(),
    });
    let scene = semio_plugin::NodeGraphScene {
        lod_json: Some(rewriting_lod_json_for_window(cfg)),
        editable: canvas.editable.then_some(true),
        marks: canvas.marks,
        selection: canvas.selection,
        interaction_domain,
        capabilities_json: canvas.capabilities_json,
        ..semio_plugin::NodeGraphScene::base(nodes, edges, viewport)
    };
    semio_plugin::scene_surface(surface_id, SemanticSurfaceKind::NodeGraph, &scene, name, None)
}
//#endregion 🔖️Render
