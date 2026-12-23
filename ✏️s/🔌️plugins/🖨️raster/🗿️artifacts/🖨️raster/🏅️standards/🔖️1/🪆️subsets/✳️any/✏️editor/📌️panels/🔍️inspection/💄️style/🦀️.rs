//! 💄️ Inspector rows of the layer style: a switch per effect and, while it is on, a control for each of its members.

use crate::terminology::RasterPlayLabels;
use crate::{raster_action, ui_label, ui_value_map, ui_value_text};
use semio_framework_pixels_layer_style::{LayerOutlinePosition, LayerStyle, MAX_OUTLINE_WIDTH, MAX_SHADOW_BLUR, MAX_SHADOW_OFFSET, MIN_OUTLINE_WIDTH};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PluginAssemblyError, UiAssemblyResult, UiText};
use semio_ui_contract as ui;
use semio_ui_locale::LabelText;

const ROOT: &str = "raster-inspector.style";

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("raster.inspector.capacity", "Raster inspection exceeds its UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(capacity)
}

/// 🎛️ How one member is edited.
enum Control<'a> {
    Text(&'a str),
    Number(f64, f64, f64),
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
            Control::Number(current, minimum, maximum) => ui::input(InputKind::Number).value(text(&current.to_string())?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.commit(text("blur")?).min(minimum).max(maximum).try_on_with(Trigger::Commit, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?,
        };
        built.disabled = !self.enabled;
        let mut row = ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{field}")).map_err(|_| capacity())?.try_child(built).map_err(|_| capacity())?;
        if !self.enabled {
            row = row.description(text(self.labels.locked_hint.as_str())?);
        }
        row.try_build().map_err(|_| capacity())
    }
}

/// 🧱️ Appends the style rows of the one selected pixel or group layer; `enabled` is false for a locked layer.
pub fn rows(layer_id: &str, style: Option<&LayerStyle>, enabled: bool, labels: &RasterPlayLabels, rows: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    let builder = Rows { layer_id, enabled, labels };
    let shadow = style.and_then(|style| style.drop_shadow.as_ref());
    rows.push(builder.row("dropShadow", labels.style_drop_shadow, Control::Toggle(shadow.is_some()))?);
    if let Some(shadow) = shadow {
        rows.push(builder.row("shadowColor", labels.style_shadow_color, Control::Text(&shadow.color))?);
        rows.push(builder.row("shadowOpacity", labels.style_shadow_opacity, Control::Number(shadow.opacity, 0.0, 1.0))?);
        rows.push(builder.row("shadowOffsetX", labels.style_shadow_offset_x, Control::Number(shadow.offset_x, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET))?);
        rows.push(builder.row("shadowOffsetY", labels.style_shadow_offset_y, Control::Number(shadow.offset_y, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET))?);
        rows.push(builder.row("shadowBlur", labels.style_shadow_blur, Control::Number(shadow.blur, 0.0, MAX_SHADOW_BLUR))?);
    }
    let outline = style.and_then(|style| style.outline.as_ref());
    rows.push(builder.row("outline", labels.style_outline, Control::Toggle(outline.is_some()))?);
    if let Some(outline) = outline {
        let positions = LayerOutlinePosition::ALL.map(|position| {
            let name = match position {
                LayerOutlinePosition::Outside => labels.style_outline_outside.as_str(),
                LayerOutlinePosition::Center => labels.style_outline_center.as_str(),
                LayerOutlinePosition::Inside => labels.style_outline_inside.as_str(),
            };
            (position.name(), name)
        });
        rows.push(builder.row("outlineColor", labels.style_outline_color, Control::Text(&outline.color))?);
        rows.push(builder.row("outlineWidth", labels.style_outline_width, Control::Number(outline.width, MIN_OUTLINE_WIDTH, MAX_OUTLINE_WIDTH))?);
        rows.push(builder.row("outlinePosition", labels.style_outline_position, Control::Choice(outline.position.name(), positions.to_vec()))?);
    }
    Ok(())
}
