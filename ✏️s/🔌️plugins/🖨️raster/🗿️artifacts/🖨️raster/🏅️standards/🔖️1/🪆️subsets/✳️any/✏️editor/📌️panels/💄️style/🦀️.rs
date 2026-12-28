//! 💄️ Raster play app panel — layer effects: a switch per effect, while it is on a control for each of its members, and
//! copy, paste and clear of whole styles. Sliders and colour pickers ride continuous presses, so both hosts show the effect
//! while it is dragged, the release is one edit and a cancelled press leaves no trace. A panel of its own, so that seven open effects never crowd the inspector out
//! of the document node budget.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use crate::{raster_action, ui_label, ui_value_map, ui_value_text};
use semio_plugin::activation_target;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, UiAssemblyResult, UiText};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_s_artifact_raster_raster_model::{find_layer, layer_node_id, layer_protection, layer_style, RasterLayerNode, LayerOutlinePosition, LayerStyle, MAX_GLOW_SIZE, MAX_OUTLINE_WIDTH, MAX_SHADOW_BLUR, MAX_SHADOW_OFFSET, MIN_OUTLINE_WIDTH};
use semio_ui_contract as ui;
use semio_ui_locale::{LabelText, LocalizedLabel};

pub const RASTER_PLAY_BODY_LAYER_STYLE: &str = "raster.play.layer-style";
pub const RASTER_PLAY_LAYER_STYLE_TAB_ID: &str = "raster.panel.layer-style";
const ROOT: &str = "raster-layer-style";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_LAYER_STYLE_TAB_ID.into()), label: LocalizedLabel::native("Layer Effects", "Ebeneneffekte"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_LAYER_STYLE.into()), children: Vec::new() }
}

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("raster.inspector.capacity", "Raster inspection exceeds its UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(capacity)
}

/// 🎛️ How one member is edited.
enum Control<'a> {
    Text(&'a str),
    Color(&'a str),
    Slider(f64, f64, f64, f64),
    Toggle(bool),
    Choice(&'a str, Vec<(&'a str, &'a str)>),
}

struct Rows<'a> {
    layer_id: &'a str,
    enabled: bool,
    labels: &'a RasterPlayLabels,
}

impl Rows<'_> {
    fn row(&self, field: &str, label: LabelText, control: Control<'_>) -> UiAssemblyResult<BuiltNode> {
        let args = ui_value_map([("layerId", ui_value_text(self.layer_id)?), ("field", ui_value_text(field)?)])?;
        let (action, args) = raster_action("editLayerStyle", Some(args))?;
        let args = args.ok_or_else(capacity)?;
        let id = format!("{ROOT}.{field}.input");
        let mut built = match control {
            Control::Toggle(on) => ui::toggle(on).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?,
            Control::Choice(current, choices) => {
                let mut input = ui::select(text(current)?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?;
                for (value, name) in choices {
                    input = input.try_item(text(value)?, ui_label(name)?).map_err(|_| capacity())?;
                }
                input.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?
            }
            Control::Text(current) => ui::input(InputKind::Text).value(text(current)?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.commit(text("blur")?).try_on_with(Trigger::Commit, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?,
            Control::Color(current) => ui::input(InputKind::Color).value(text(current)?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?,
            Control::Slider(current, minimum, maximum, step) => ui::slider(current).min(minimum).max(maximum).step(step).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?,
        };
        built.disabled = !self.enabled;
        let mut row = ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{field}")).map_err(|_| capacity())?.try_child(built).map_err(|_| capacity())?;
        if !self.enabled {
            row = row.description(text(self.labels.locked_hint.as_str())?);
        }
        row.try_build().map_err(|_| capacity())
    }
}

/// 🧱️ Appends the style rows of the one selected pixel or group layer to the shadow, outline-and-glow and overlay sections;
/// `enabled` is false for a locked layer.
fn rows(layer_id: &str, style: Option<&LayerStyle>, enabled: bool, labels: &RasterPlayLabels, [shadows, edges, overlays]: &mut [Vec<BuiltNode>; 3]) -> UiAssemblyResult<()> {
    let builder = Rows { layer_id, enabled, labels };
    let shadow = style.and_then(|style| style.drop_shadow.as_ref());
    shadows.push(builder.row("dropShadow", labels.style_drop_shadow, Control::Toggle(shadow.is_some()))?);
    if let Some(shadow) = shadow {
        shadows.push(builder.row("shadowColor", labels.style_shadow_color, Control::Color(&shadow.color))?);
        shadows.push(builder.row("shadowOpacity", labels.style_shadow_opacity, Control::Slider(shadow.opacity, 0.0, 1.0, 0.01))?);
        shadows.push(builder.row("shadowOffsetX", labels.style_shadow_offset_x, Control::Slider(shadow.offset_x, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET, 1.0))?);
        shadows.push(builder.row("shadowOffsetY", labels.style_shadow_offset_y, Control::Slider(shadow.offset_y, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET, 1.0))?);
        shadows.push(builder.row("shadowBlur", labels.style_shadow_blur, Control::Slider(shadow.blur, 0.0, MAX_SHADOW_BLUR, 1.0))?);
    }
    let outline = style.and_then(|style| style.outline.as_ref());
    edges.push(builder.row("outline", labels.style_outline, Control::Toggle(outline.is_some()))?);
    if let Some(outline) = outline {
        let positions = LayerOutlinePosition::ALL.map(|position| {
            let name = match position {
                LayerOutlinePosition::Outside => labels.style_outline_outside.as_str(),
                LayerOutlinePosition::Center => labels.style_outline_center.as_str(),
                LayerOutlinePosition::Inside => labels.style_outline_inside.as_str(),
            };
            (position.name(), name)
        });
        edges.push(builder.row("outlineColor", labels.style_outline_color, Control::Text(&outline.color))?);
        edges.push(builder.row("outlineWidth", labels.style_outline_width, Control::Slider(outline.width, MIN_OUTLINE_WIDTH, MAX_OUTLINE_WIDTH, 0.5))?);
        edges.push(builder.row("outlinePosition", labels.style_outline_position, Control::Choice(outline.position.name(), positions.to_vec()))?);
    }
    let inner = style.and_then(|style| style.inner_shadow.as_ref());
    shadows.push(builder.row("innerShadow", labels.style_inner_shadow, Control::Toggle(inner.is_some()))?);
    if let Some(shadow) = inner {
        shadows.push(builder.row("innerShadowColor", labels.style_shadow_color, Control::Color(&shadow.color))?);
        shadows.push(builder.row("innerShadowOpacity", labels.style_shadow_opacity, Control::Slider(shadow.opacity, 0.0, 1.0, 0.01))?);
        shadows.push(builder.row("innerShadowOffsetX", labels.style_shadow_offset_x, Control::Slider(shadow.offset_x, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET, 1.0))?);
        shadows.push(builder.row("innerShadowOffsetY", labels.style_shadow_offset_y, Control::Slider(shadow.offset_y, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET, 1.0))?);
        shadows.push(builder.row("innerShadowBlur", labels.style_shadow_blur, Control::Slider(shadow.blur, 0.0, MAX_SHADOW_BLUR, 1.0))?);
    }
    for (effect, glow, label, members) in [
        ("outerGlow", style.and_then(|style| style.outer_glow.as_ref()), labels.style_outer_glow, ["outerGlowColor", "outerGlowOpacity", "outerGlowSize"]),
        ("innerGlow", style.and_then(|style| style.inner_glow.as_ref()), labels.style_inner_glow, ["innerGlowColor", "innerGlowOpacity", "innerGlowSize"]),
    ] {
        edges.push(builder.row(effect, label, Control::Toggle(glow.is_some()))?);
        if let Some(glow) = glow {
            edges.push(builder.row(members[0], labels.style_glow_color, Control::Color(&glow.color))?);
            edges.push(builder.row(members[1], labels.style_glow_opacity, Control::Slider(glow.opacity, 0.0, 1.0, 0.01))?);
            edges.push(builder.row(members[2], labels.style_glow_size, Control::Slider(glow.size, 0.0, MAX_GLOW_SIZE, 1.0))?);
        }
    }
    let overlay = style.and_then(|style| style.color_overlay.as_ref());
    overlays.push(builder.row("colorOverlay", labels.style_color_overlay, Control::Toggle(overlay.is_some()))?);
    if let Some(overlay) = overlay {
        overlays.push(builder.row("overlayColor", labels.style_overlay_color, Control::Text(&overlay.color))?);
    }
    let gradient = style.and_then(|style| style.gradient_overlay.as_ref());
    overlays.push(builder.row("gradientOverlay", labels.style_gradient_overlay, Control::Toggle(gradient.is_some()))?);
    if let Some(gradient) = gradient {
        overlays.push(builder.row("gradientFrom", labels.style_gradient_from, Control::Text(&gradient.from))?);
        overlays.push(builder.row("gradientTo", labels.style_gradient_to, Control::Text(&gradient.to))?);
        overlays.push(builder.row("gradientAngle", labels.style_gradient_angle, Control::Slider(gradient.angle, -360.0, 360.0, 1.0))?);
    }
    Ok(())
}

/// 📋️ Appends copy, paste and clear of whole styles for the selected layers; they act on the framework selection.
fn clipboard_rows(copyable: bool, pasteable: bool, clearable: bool, labels: &RasterPlayLabels, rows: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    for (key, command, label, enabled) in [("copy", "copyLayerStyle", labels.style_copy, copyable), ("paste", "pasteLayerStyle", labels.style_paste, pasteable), ("clear", "clearLayerStyle", labels.style_clear, clearable)] {
        let (action, args) = raster_action(command, None)?;
        let row = ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.disabled(!enabled);
        rows.push(row.target(activation_target((action, args))?).try_build().map_err(|_| capacity())?);
    }
    Ok(())
}

/// 🖼️ The effects of the selected pixel and group layers; one selected layer shows its members, several take paste and clear.
pub fn render(document: &RasterDocument, runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let selected: Vec<_> = selected_ids.iter().filter_map(|id| find_layer(&document.layers, id)).collect();
    let mut effects: [Vec<BuiltNode>; 3] = Default::default();
    let mut built = Vec::new();
    if !selected.is_empty() && selected.iter().all(|layer| !matches!(layer, RasterLayerNode::Adjustment { .. })) {
        let editable = selected.iter().all(|layer| layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable));
        if let [layer] = selected[..] {
            rows(layer_node_id(layer), layer_style(layer), editable, labels, &mut effects)?;
        }
        let styled = selected.iter().any(|layer| layer_style(layer).is_some());
        clipboard_rows(selected.len() == 1 && styled, editable && !runtime.copied_layer_style.is_empty(), editable && styled, labels, &mut built)?;
    } else {
        built.push(ui::tree_item(ui_label(labels.style_hint.as_str())?).try_id(format!("{ROOT}.hint")).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?);
    }
    let [shadows, edges, overlays] = effects;
    let mut tree = PanelTreeBuilder::new(ROOT)?;
    for (key, label, section) in [("shadows", labels.style_shadows_section, shadows), ("edges", labels.style_edges_section, edges), ("overlays", labels.style_overlays_section, overlays), ("effects", labels.style_section, built)] {
        if !section.is_empty() {
            tree = tree.section(format!("{ROOT}.{key}"), Some(ui_label(label.as_str())?), true, semio_plugin::ui_node_list(section.into_iter().map(Ok))?)?;
        }
    }
    tree.build()
}
