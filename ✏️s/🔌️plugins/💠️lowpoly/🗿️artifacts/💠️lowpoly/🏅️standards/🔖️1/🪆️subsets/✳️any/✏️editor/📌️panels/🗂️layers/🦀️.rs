//! 🗂️ Lowpoly play app panel — the active object's paint layer stack.

use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{active_object, LowpolyView};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, lowpoly_controller_id, ui_value_text, ui_label, ui_value_map, ui_value_number};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_target;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{tree_item_with_action, ui_node_list, HasChildren};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{color_hex, used_paint_colors, LOWPOLY_PAINT_TEXTURE_CHOICES, PAINT_BLEND_MODE_IDS, PAINT_DEFAULT_SWATCHES};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_texture;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyObject;
use semio_ui_contract as ui;
use semio_ui_contract::HasStackLayout;
use semio_ui_contract::TREE_ROW_REORDER_MIME;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_BODY_LAYERS: &str = "lowpoly.play.layers";
const LOWPOLY_PANEL_TAB_LAYERS_ID: &str = "framework.panel.layers";
/// 📏️ The most colours of the document the palette offers beside the default swatches.
const DOCUMENT_COLOR_LIMIT: usize = 10;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(LOWPOLY_PANEL_TAB_LAYERS_ID.into()), label: LocalizedLabel::native("Layers", "Ebenen"), group: PanelGroup::Workbench, body_key: Some(LOWPOLY_PLAY_BODY_LAYERS.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎭️ The localized name of the layer's blend mode.
fn blend_label(mode: &str, labels: &LowpolyLabels) -> semio_ui_locale::LabelText {
    let modes = blend_labels(labels);
    PAINT_BLEND_MODE_IDS.iter().position(|id| *id == mode).map_or(modes[0], |at| modes[at])
}

fn blend_labels(labels: &LowpolyLabels) -> [semio_ui_locale::LabelText; 7] {
    [labels.blend_normal, labels.blend_multiply, labels.blend_screen, labels.blend_overlay, labels.blend_add, labels.blend_darken, labels.blend_lighten]
}

/// 🗂️ One paint-layer row: a thumbnail of its own pixels, draggable onto another row (the tree's drop sends `paintLayer`), renamed
/// inline by double click or F2, and selected by a click (`setActivePaintLayer`). The layers panel binds no interaction
/// domain — a paint layer is not a mesh pick target — so the row selects through its own target.
fn layer_row(index: usize, layer: &LowpolyPaintLayer, active: usize, side: usize, labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly layer row admission failed");
    let text = |value: String| UiText::try_from_string(value).map_err(|_| full());
    let target = row_target(lowpoly_controller_id(), Some(ui_value_map([("layerIndex", ui_value_number(index as f64))])?), Some("setActivePaintLayer"))?;
    let icon = semio_framework_ui_row_thumbnail::render(&layer.pixels, side, side).unwrap_or_else(|| "layers".into());
    let mut drag_data = semio_plugin::UiFixedMap::default();
    drag_data.try_insert(text(TREE_ROW_REORDER_MIME.into())?, text(format!("{{\"op\":\"drop\",\"index\":{index}}}"))?).map_err(|_| full())?;
    let (rename, args) = lowpoly_action("paintLayer", Some(ui_value_map([("op", ui_value_text("rename")?), ("index", ui_value_number(index as f64)), ("value", ui_value_text(&layer.name)?)])?))?;
    ui::tree_item(ui_label(&layer.name)?)
        .try_id(format!("lowpoly-layer:{index}"))
        .map_err(|_| full())?
        .description(text(format!("{:.0} % · {}", layer.opacity * 100.0, blend_label(&layer.blend_mode, labels).as_str()))?)
        .icon(text(icon)?)
        .selected(index == active)
        .draggable(true)
        .drag_data(drag_data)
        .target(target)
        .try_on_with(Trigger::Commit, rename, args.ok_or_else(full)?)
        .map_err(|_| full())?
        .try_build()
        .map_err(|_| full())
}

/// 🔘️ One button row of the active layer: `paintLayer` with `op` on layer `index`, `value` as the op's argument.
fn op_row(op: &str, key: &str, label: &str, index: usize, value: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let mut args = vec![("op", ui_value_text(op)?), ("index", ui_value_number(index as f64))];
    if let Some(value) = value {
        args.push(("value", ui_value_text(value)?));
    }
    tree_item_with_action(format!("lowpoly-layer-op:{key}"), ui_label(label)?, None, lowpoly_action("paintLayer", Some(ui_value_map(args)?))?)
}

/// ✏️ One text field row of the active layer: a change sends `paintLayer` with `op` and the typed value.
fn field_row(op: &str, label: &str, index: usize, current: String) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly layer field admission failed");
    let (action, args) = lowpoly_action("paintLayer", Some(ui_value_map([("op", ui_value_text(op)?), ("index", ui_value_number(index as f64))])?))?;
    let mut input = ui::input(InputKind::Text).value(UiText::try_from_string(current).map_err(|_| full())?).commit(UiText::try_from_str("blur").ok_or_else(full)?).try_id(format!("lowpoly-layer-field:{op}.input")).map_err(|_| full())?.try_label(label).map_err(|_| full())?;
    input = match args {
        Some(args) => input.try_on_with(Trigger::Commit, action, args),
        None => input.try_on(Trigger::Commit, action),
    }
    .map_err(|_| full())?;
    ui::tree_item(ui_label(label)?).try_id(format!("lowpoly-layer-field:{op}")).map_err(|_| full())?.try_child(input.try_build().map_err(|_| full())?).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🎚️ The opacity slider of the active layer: one `paintLayer` edit when the drag is released.
fn opacity_row(label: &str, index: usize, opacity: f32) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly layer opacity admission failed");
    let (action, args) = lowpoly_action("paintLayer", Some(ui_value_map([("op", ui_value_text("opacity")?), ("index", ui_value_number(index as f64))])?))?;
    let mut slider = ui::slider(f64::from(opacity)).min(0.0).max(1.0).step(0.05).try_id("lowpoly-layer-field:opacity.input").map_err(|_| full())?.try_label(label).map_err(|_| full())?;
    slider = match args {
        Some(args) => slider.try_on_with(Trigger::Commit, action, args),
        None => slider.try_on(Trigger::Commit, action),
    }
    .map_err(|_| full())?;
    ui::tree_item(ui_label(label)?).try_id("lowpoly-layer-field:opacity").map_err(|_| full())?.try_child(slider.try_build().map_err(|_| full())?).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🎭️ The blend mode of the active layer: one select whose choice sends `paintLayer`.
fn blend_row(layer: &LowpolyPaintLayer, index: usize, labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly layer blend admission failed");
    let text = |value: &str| UiText::try_from_string(value.to_string()).map_err(|_| full());
    let mut select = ui::select(text(&layer.blend_mode)?);
    for (mode, label) in PAINT_BLEND_MODE_IDS.iter().zip(blend_labels(labels)) {
        select = select.try_item(text(mode)?, ui_label(label.as_str())?).map_err(|_| full())?;
    }
    let (action, args) = lowpoly_action("paintLayer", Some(ui_value_map([("op", ui_value_text("blend")?), ("index", ui_value_number(index as f64))])?))?;
    let select = select.try_id("lowpoly-layer-field:blend.input").map_err(|_| full())?.try_label(labels.blend_mode.as_str()).map_err(|_| full())?;
    let select = select.try_on_with(Trigger::Change, action, args.ok_or_else(full)?).map_err(|_| full())?;
    ui::tree_item(ui_label(labels.blend_mode.as_str())?).try_id("lowpoly-layer-field:blend").map_err(|_| full())?.try_child(select.try_build().map_err(|_| full())?).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🎚️ Every edit of the active layer.
/// ➕️ Adds a paint layer to the active object, including an empty stack.
fn add_layer_row(labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action("lowpoly-layer-op:add", ui_label(labels.layer_add.as_str())?, None, lowpoly_action("addPaintLayer", None)?)
}

fn active_rows(layer: &LowpolyPaintLayer, index: usize, count: usize, labels: &LowpolyLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = vec![
        field_row("rename", labels.layer_name.as_str(), index, layer.name.clone())?,
        opacity_row(labels.layer_opacity.as_str(), index, layer.opacity)?,
        op_row("visible", "visible", if layer.visible { labels.layer_hide.as_str() } else { labels.layer_show.as_str() }, index, None)?,
        add_layer_row(labels)?,
        op_row("duplicate", "duplicate", labels.layer_duplicate.as_str(), index, None)?,
        op_row("delete", "delete", labels.layer_delete.as_str(), index, None)?,
        op_row("mergeDown", "merge", labels.layer_merge.as_str(), index, None)?,
        op_row("clear", "clear", labels.layer_clear.as_str(), index, None)?,
    ];
    if index + 1 < count {
        rows.push(op_row("move", "up", labels.layer_up.as_str(), index, Some(&(index + 1).to_string()))?);
    }
    if index > 0 {
        rows.push(op_row("move", "down", labels.layer_down.as_str(), index, Some(&(index - 1).to_string()))?);
    }
    rows.push(blend_row(layer, index, labels)?);
    Ok(rows)
}

/// 🎨️ The square-and-hue picker with its hex field: every change sends `paintColor`.
fn picker_row(rgba: [u8; 4], labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly colour picker admission failed");
    let (action, _) = lowpoly_action("paintColor", None)?;
    let copy = ui::ColorInputLabels { hex: ui_label(labels.color_hex_code.as_str())?, alpha: ui_label(labels.brush_opacity.as_str())? };
    let components = rgba.map(|channel| f64::from(channel) / 255.0);
    let picker = ui::color_input(ui_label(labels.paint_color.as_str())?, copy)
        .try_color(&components, false, |mut input| {
            for trigger in [Trigger::Change, Trigger::Commit] {
                let Ok(args) = ui_value_map([]) else { return Err(input) };
                input = input.try_on_with(trigger, action.clone(), args).map_err(|(input, _)| input)?;
            }
            Ok(input)
        }, Ok)
        .map_err(|_| full())?;
    let picker = picker.try_id("lowpoly-paint-color.input").map_err(|_| full())?;
    ui::tree_item(ui_label(labels.paint_color.as_str())?).try_id("lowpoly-paint-color").map_err(|_| full())?.try_child(BuiltNode::from(picker)).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🟪️ One strip of swatches: a click on a cell chooses that colour.
fn swatch_row(key: &str, label: &str, colors: &[[u8; 3]], labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly swatch row admission failed");
    let text = |value: String| UiText::try_from_string(value).map_err(|_| full());
    let mut row = ui::row().try_id(format!("lowpoly-{key}.swatches")).map_err(|_| full())?.wrap(true);
    for (index, color) in colors.iter().enumerate() {
        let hex = color_hex(*color);
        let mut cell = ui::input(InputKind::Color)
            .value(text(hex.clone())?)
            .commit(text("swatch".into())?)
            .try_id(format!("lowpoly-{key}.{index}"))
            .map_err(|_| full())?
            .try_label(&format!("{} {hex}", labels.color_swatch.as_str()))
            .map_err(|_| full())?;
        for trigger in [Trigger::Change, Trigger::Commit] {
            let (action, _) = lowpoly_action("paintColor", None)?;
            cell = cell.try_on_with(trigger, action, ui_value_map([])?).map_err(|_| full())?;
        }
        row = row.try_child(cell.try_build().map_err(|_| full())?).map_err(|_| full())?;
    }
    ui::tree_item(ui_label(label)?).try_id(format!("lowpoly-{key}")).map_err(|_| full())?.try_child(row.try_build().map_err(|_| full())?).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🖼️ The colours the document's textures show besides the default swatches.
fn document_colors(objects: &[LowpolyObject]) -> Vec<[u8; 3]> {
    let textures: Vec<_> = objects.iter()
        .filter(|object| object.paint_layers.iter().any(|layer| layer.visible && layer.opacity > 0.0 && !layer.pixels.is_empty()))
        .filter_map(|object| cached_texture(object).ok().map(|texture| (texture, object.texture_side())))
        .collect();
    used_paint_colors(textures.iter().map(|(texture, side)| (texture.composite.as_slice(), *side)), DOCUMENT_COLOR_LIMIT)
}

/// 🎨️ The picker, the default palette and the document's colours.
fn color_rows(view: LowpolyView<'_>, labels: &LowpolyLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let config = view.config;
    let mut rows = vec![
        picker_row([config.paint_color_r, config.paint_color_g, config.paint_color_b, config.paint_color_a], labels)?,
        swatch_row("palette", labels.color_palette.as_str(), &PAINT_DEFAULT_SWATCHES, labels)?,
    ];
    let used = document_colors(&view.snapshot.objects);
    if !used.is_empty() {
        rows.push(swatch_row("used", labels.color_used.as_str(), &used, labels)?);
    }
    Ok(rows)
}

/// 🔲️ The side of the object's paint texture: a choice resizes it and resamples every layer.
fn texture_rows(side: usize, labels: &LowpolyLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let full = || PluginAssemblyError::new("ui.fixed-capacity", "lowpoly texture size admission failed");
    let text = |value: String| UiText::try_from_string(value).map_err(|_| full());
    let mut sides = LOWPOLY_PAINT_TEXTURE_CHOICES.to_vec();
    if !sides.contains(&(side as u32)) {
        sides.insert(0, side as u32);
    }
    let mut select = ui::select(text(side.to_string())?);
    for choice in sides {
        select = select.try_item(text(choice.to_string())?, ui_label(format!("{choice} × {choice}"))?).map_err(|_| full())?;
    }
    let (action, _) = lowpoly_action("resizePaintTexture", None)?;
    let select = select
        .try_id("lowpoly-texture-size.input")
        .map_err(|_| full())?
        .try_label(labels.texture_size.as_str())
        .map_err(|_| full())?
        .try_on_with(Trigger::Change, action, ui_value_map([])?)
        .map_err(|_| full())?;
    Ok(vec![
        ui::tree_item(ui_label(labels.texture_size.as_str())?).try_id("lowpoly-texture-size").map_err(|_| full())?.try_child(select.try_build().map_err(|_| full())?).map_err(|_| full())?.try_build().map_err(|_| full())?,
        tree_item_with_action("lowpoly-texture-export", ui_label(labels.texture_export.as_str())?, None, lowpoly_action("exportPaintTexture", None)?)?,
        tree_item_with_action("lowpoly-texture-import", ui_label(labels.texture_import.as_str())?, None, lowpoly_action("loadPaintTextureRequest", None)?)?,
    ])
}

pub fn render(view: LowpolyView<'_>, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let object = active_object(view);
    let layers = object.map_or(&[][..], |entry| entry.paint_layers.as_slice());
    let active_layer = view.config.active_paint_layer;
    let side = object.map_or(0, |entry| entry.texture_side());
    let entries: Vec<_> = layers.iter().enumerate().collect();
    PanelTreeBuilder::new("lowpoly-play-layers")?
        .section("lowpoly-play-layers.texture", Some(ui_label(labels.texture_size.as_str())?), true, ui_node_list(match object {
            Some(_) => texture_rows(side, labels)?,
            None => Vec::new(),
        }.into_iter().map(Ok))?)?
        .section("lowpoly-play-layers.color", Some(ui_label(labels.paint_color.as_str())?), true, ui_node_list(color_rows(view, labels)?.into_iter().map(Ok))?)?
        .window_section(windows, "lowpoly-play-layers.paint", Some(ui_label(labels.paint_layers.as_str())?), true, &entries, |(index, layer)| layer_row(*index, layer, active_layer as usize, side, labels))?
        .section("lowpoly-play-layers.active", Some(ui_label(labels.layer_active.as_str())?), true, ui_node_list(match layers.get(active_layer as usize) {
            Some(layer) => active_rows(layer, active_layer as usize, layers.len(), labels)?,
            None if object.is_some() => vec![add_layer_row(labels)?],
            None => Vec::new(),
        }.into_iter().map(Ok))?)?
        .drop_action(lowpoly_action("paintLayer", None)?.0)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
