//! 🔤️ Inspector rows of the text or shape one layer holds: every member as a control, and the way back to plain pixels.

use crate::terminology::RasterPlayLabels;
use crate::{raster_action, ui_label, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PluginAssemblyError, UiAssemblyResult, UiText};
use semio_s_artifact_raster_raster_content::{RasterFontFamily, RasterLayerContent, RasterShape, BOLD_FONT_WEIGHT, MAX_POLYGON_SIDES, MIN_POLYGON_SIDES, REGULAR_FONT_WEIGHT};
use semio_ui_contract as ui;
use semio_ui_locale::LabelText;

const ROOT: &str = "raster-inspector.content";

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
        let (action, args) = raster_action("editLayerContent", Some(args))?;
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

    fn rasterize(&self) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = raster_action("rasterizeLayer", Some(ui_value_map([("layerId", ui_value_text(self.layer_id)?)])?))?;
        let mut button = ui::button(ui_label(self.labels.turn_into_pixels.as_str())?).try_id(format!("{ROOT}.rasterize.input")).map_err(|_| capacity())?.try_on_with(Trigger::Activate, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        button.disabled = !self.enabled;
        ui::tree_item(ui_label(self.labels.turn_into_pixels.as_str())?).try_id(format!("{ROOT}.rasterize")).map_err(|_| capacity())?.try_child(button).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
    }
}

/// 🧱️ Appends the rows of `content`, held by the one selected layer; `enabled` is false for a locked layer.
pub fn rows(layer_id: &str, content: &RasterLayerContent, enabled: bool, labels: &RasterPlayLabels, rows: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    let builder = Rows { layer_id, enabled, labels };
    let extent = 16384.0;
    match content {
        RasterLayerContent::Text { text: value, font_family, size, weight, italic, alignment, color, line_height, box_width } => {
            let families = RasterFontFamily::ALL.map(|family| (family.name(), family.face(false))).to_vec();
            let alignments = vec![("left", labels.align_left.as_str()), ("center", labels.align_center.as_str()), ("right", labels.align_right.as_str())];
            let placed = match alignment {
                semio_s_artifact_raster_raster_content::RasterTextAlignment::Left => "left",
                semio_s_artifact_raster_raster_content::RasterTextAlignment::Center => "center",
                semio_s_artifact_raster_raster_content::RasterTextAlignment::Right => "right",
            };
            rows.push(builder.row("text", labels.content_text.clone(), Control::Text(value))?);
            rows.push(builder.row("fontFamily", labels.font_family.clone(), Control::Choice(font_family.name(), families))?);
            rows.push(builder.row("size", labels.font_size.clone(), Control::Number(*size, 1.0, 1024.0))?);
            let (regular, bold) = (REGULAR_FONT_WEIGHT.to_string(), BOLD_FONT_WEIGHT.to_string());
            let weights = vec![(regular.as_str(), labels.weight_regular.as_str()), (bold.as_str(), labels.weight_bold.as_str())];
            rows.push(builder.row("weight", labels.font_weight.clone(), Control::Choice(if *weight == BOLD_FONT_WEIGHT { &bold } else { &regular }, weights))?);
            if font_family.has_italic() {
                rows.push(builder.row("italic", labels.italic.clone(), Control::Toggle(*italic))?);
            }
            rows.push(builder.row("alignment", labels.text_alignment.clone(), Control::Choice(placed, alignments))?);
            rows.push(builder.row("color", labels.text_color.clone(), Control::Text(color))?);
            rows.push(builder.row("lineHeight", labels.line_height.clone(), Control::Number(*line_height, 0.5, 4.0))?);
            rows.push(builder.row("boxWidth", labels.box_width.clone(), Control::Number(box_width.unwrap_or(0.0), 0.0, extent))?);
        }
        RasterLayerContent::Shape { shape, fill, stroke } => {
            let kinds = vec![("rectangle", labels.shape_rectangle.as_str()), ("roundedRectangle", labels.shape_rounded_rectangle.as_str()), ("ellipse", labels.shape_ellipse.as_str()), ("line", labels.shape_line.as_str()), ("polygon", labels.shape_polygon.as_str())];
            rows.push(builder.row("shape", labels.shape_kind.clone(), Control::Choice(shape.parts().0, kinds))?);
            if let RasterShape::Polygon { points } = shape {
                rows.push(builder.row("sides", labels.shape_sides.clone(), Control::Number(points.len() as f64, f64::from(MIN_POLYGON_SIDES), f64::from(MAX_POLYGON_SIDES)))?);
            }
            let mut number = |field: &str, label: &LabelText, value: f64, minimum: f64| -> UiAssemblyResult<()> {
                rows.push(builder.row(field, label.clone(), Control::Number(value, minimum, extent))?);
                Ok(())
            };
            match shape {
                RasterShape::Rectangle { x, y, width, height } | RasterShape::Ellipse { x, y, width, height } | RasterShape::RoundedRectangle { x, y, width, height, .. } => {
                    number("x", &labels.shape_x, *x, -extent)?;
                    number("y", &labels.shape_y, *y, -extent)?;
                    number("width", &labels.shape_width, *width, 1.0)?;
                    number("height", &labels.shape_height, *height, 1.0)?;
                    if let RasterShape::RoundedRectangle { radius, .. } = shape {
                        number("radius", &labels.corner_radius, *radius, 0.0)?;
                    }
                }
                RasterShape::Line { x1, y1, x2, y2 } => {
                    number("x", &labels.shape_x, *x1, -extent)?;
                    number("y", &labels.shape_y, *y1, -extent)?;
                    number("x2", &labels.line_end_x, *x2, -extent)?;
                    number("y2", &labels.line_end_y, *y2, -extent)?;
                }
                RasterShape::Polygon { .. } => {}
            }
            if !matches!(shape, RasterShape::Line { .. }) {
                rows.push(builder.row("fill", labels.shape_fill.clone(), Control::Text(fill.as_deref().unwrap_or("")))?);
            }
            rows.push(builder.row("stroke", labels.shape_stroke.clone(), Control::Text(stroke.as_ref().map_or("", |stroke| stroke.color.as_str())))?);
            rows.push(builder.row("strokeWidth", labels.stroke_width.clone(), Control::Number(stroke.as_ref().map_or(4.0, |stroke| stroke.width), 0.1, 1024.0))?);
            if !matches!(shape, RasterShape::Line { .. }) {
                let position = stroke.as_ref().map_or("center", |stroke| stroke.position.name());
                rows.push(builder.row("strokePosition", labels.stroke_position.clone(), Control::Choice(position, vec![("inside", labels.stroke_inside.as_str()), ("center", labels.stroke_center.as_str()), ("outside", labels.stroke_outside.as_str())]))?);
            }
        }
    }
    rows.push(builder.rasterize()?);
    Ok(())
}
