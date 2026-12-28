//! 🎛️ One editor per adjustment kind, shared by adjustment layers and by filter drafts: number fields step by one with the
//! arrow keys and by ten with Shift (the framework number field law). On a live editor (adjustment layers) a number field
//! is a continuous control: every typed value previews on the canvas, Enter or blur commits one edit, Escape drops it. A
//! filter draft's field commits on blur or Enter.

use super::*;
use semio_framework_value::DslValue;
use semio_plugin::UiValue;
use semio_s_artifact_raster_raster_editor_controls::{curve_points, parameter_control, with_added_point, without_point, HistogramScan, ParameterControl};
use semio_s_artifact_raster_raster_editor_session::{ui_value_bool, ui_value_number};
use semio_ui_point_plot::POINT_PLOT_EXTENSION_ID;
use semio_s_artifact_raster_raster_model::{adjustment_parameter_default, adjustment_parameter_names};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

const HISTOGRAM_COLUMNS: usize = 32;
const HISTOGRAM_STEP: usize = 1 << 14;

/// 🔗️ The command a control dispatches for one parameter path.
pub(super) type Bind<'a> = dyn Fn(&str, Option<UiValue>) -> UiAssemblyResult<(semio_plugin::ActionId, Option<UiValue>)> + 'a;

/// 🧾️ What one editor edits: the kind, the stated parameters, which of them a selection disagrees on, and its commands.
pub(super) struct Editor<'a> {
    pub kind: &'a str,
    pub prefix: &'a str,
    pub stated: &'a dyn Fn(&str) -> Option<DslValue>,
    pub mixed: &'a dyn Fn(&str) -> bool,
    pub bind: &'a Bind<'a>,
    /// 📂️ The adjustment layers a picked file sets, none for the filter draft.
    pub layers: &'a [&'a str],
    pub enabled: bool,
    pub live: bool,
    pub labels: &'a RasterPlayLabels,
}

/// 🏷️ The localized name of an adjustment kind.
pub(super) fn kind_label(kind: &str, labels: &RasterPlayLabels) -> LabelText {
    match kind {
        "levels" => labels.levels,
        "curves" => labels.curves,
        "hueSaturation" => labels.hue_saturation,
        "colorBalance" => labels.color_balance,
        "threshold" => labels.threshold,
        "posterize" => labels.posterize,
        "noise" => labels.noise,
        "exposure" => labels.exposure,
        "vibrance" => labels.vibrance,
        "lut" => labels.colour_lookup,
        _ => labels.brightness_contrast,
    }
}

fn parameter_label(kind: &str, name: &str, labels: &RasterPlayLabels) -> LabelText {
    match name {
        "brightness" => labels.brightness,
        "contrast" => labels.contrast,
        "channel" => labels.channel,
        "inputBlack" => labels.input_black,
        "inputWhite" => labels.input_white,
        "gamma" => labels.gamma_hundredths,
        "outputBlack" => labels.output_black,
        "outputWhite" => labels.output_white,
        "hue" => labels.blend_hue,
        "saturation" => labels.saturation,
        "lightness" => labels.lightness,
        "shadows" => labels.shadows,
        "midtones" => labels.midtones,
        "highlights" => labels.highlights,
        "preserveLuminosity" => labels.preserve_luminosity,
        "level" => labels.threshold,
        "levels" => labels.posterize_levels,
        "seed" => labels.seed,
        "amount" => labels.noise_amount,
        "distribution" => labels.distribution,
        "monochrome" => labels.monochrome,
        "exposure" => labels.exposure_hundredths,
        "offset" => labels.exposure_offset,
        "vibrance" => labels.vibrance,
        "cube" => labels.cube_table,
        _ => kind_label(kind, labels),
    }
}

fn choice_label(choice: &str, labels: &RasterPlayLabels) -> LabelText {
    match choice {
        "red" => labels.red,
        "green" => labels.green,
        "blue" => labels.blue,
        "uniform" => labels.uniform,
        "gaussian" => labels.gaussian,
        _ => labels.channel_rgb,
    }
}

fn row(id: &str, label: &str, controls: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut row = ui::tree_item(ui_label(label)?).try_id(id).map_err(|_| capacity())?;
    for control in controls {
        row = row.try_child(control).map_err(|_| capacity())?;
    }
    row.try_build().map_err(|_| capacity())
}

impl Editor<'_> {
    fn value(&self, name: &str) -> Option<DslValue> {
        (self.stated)(name).or_else(|| adjustment_parameter_default(self.kind, name))
    }

    fn number(&self, name: &str) -> f64 {
        self.value(name).and_then(|value| value.as_f64()).unwrap_or(0.0)
    }

    /// 🔢️ One number field of `path`, blank when the selection disagrees.
    fn field(&self, path: &str, label: &str, value: f64, minimum: f64, maximum: f64, step: f64) -> UiAssemblyResult<BuiltNode> {
        let mixed = (self.mixed)(semio_s_artifact_raster_raster_editor_controls::parameter_of(path));
        let shown = if mixed { String::new() } else { value.to_string() };
        let (action, args) = (self.bind)(path, None)?;
        let mut input = ui::input(InputKind::Number).value(text(&shown)?).min(minimum).max(maximum).step(step);
        if !self.live {
            input = input.commit(text("blur")?);
        }
        let control_path = path.strip_suffix(".percent").unwrap_or(path);
        let mut input = input.try_id(format!("{}.{control_path}.input", self.prefix)).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
        if mixed {
            input = input.placeholder(ui_label(self.labels.mixed.as_str())?);
        }
        let trigger = if self.live { Trigger::Change } else { Trigger::Commit };
        let mut control = input.try_on_with(trigger, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        control.disabled = !self.enabled;
        Ok(control)
    }

    fn choice(&self, name: &str, label: &str, choices: &[&str]) -> UiAssemblyResult<BuiltNode> {
        let current = if (self.mixed)(name) { String::new() } else { self.value(name).and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default() };
        let (action, args) = (self.bind)(name, None)?;
        let mut picker = ui::select(text(&current)?).try_id(format!("{}.{name}.input", self.prefix)).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
        for choice in choices {
            picker = picker.try_item(text(choice)?, ui_label(choice_label(choice, self.labels).as_str())?).map_err(|_| capacity())?;
        }
        let mut control = picker.try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        control.disabled = !self.enabled;
        Ok(control)
    }

    /// 📂️ The button that opens the `.cube` picker.
    fn file(&self, name: &str) -> UiAssemblyResult<BuiltNode> {
        let layers = ui_value_list(self.layers.iter().map(|layer| ui_value_text(layer)).collect::<UiAssemblyResult<Vec<_>>>()?)?;
        let (action, args) = raster_action("importCube", Some(ui_value_map([("layerIds", layers)])?))?;
        let mut control = ui::button(ui_label(self.labels.load_cube.as_str())?).try_id(format!("{}.{name}.input", self.prefix)).map_err(|_| capacity())?.try_on_with(Trigger::Activate, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        control.disabled = !self.enabled;
        Ok(control)
    }

    fn flag(&self, name: &str, label: &str) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = (self.bind)(name, None)?;
        let on = !(self.mixed)(name) && self.value(name).and_then(|value| value.as_bool()).unwrap_or(false);
        let mut control = ui::toggle(on).try_id(format!("{}.{name}.input", self.prefix)).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        control.disabled = !self.enabled;
        Ok(control)
    }

    fn write_points(&self, points: &[[u8; 2]]) -> UiAssemblyResult<(semio_plugin::ActionId, Option<UiValue>)> {
        let rows = points.iter().map(|[input, output]| ui_value_list([ui_value_number(*input), ui_value_number(*output)])).collect::<UiAssemblyResult<Vec<_>>>()?;
        (self.bind)("points", Some(ui_value_list(rows)?))
    }

    fn remove_button(&self, id: &str, label: &str, points: &[[u8; 2]]) -> UiAssemblyResult<BuiltNode> {
        let (action, args) = self.write_points(points)?;
        let mut control = ui::button(ui_label(label)?).try_id(id).map_err(|_| capacity())?.try_on_with(Trigger::Activate, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
        control.disabled = !self.enabled;
        Ok(control)
    }

    /// 📍️ The curve as draggable points above the numeric rows: a drag previews every step and commits one edit.
    fn plot(&self, points: &[[u8; 2]]) -> UiAssemblyResult<BuiltNode> {
        let pair = |x: u8, y: u8| ui_value_list([ui_value_number(x), ui_value_number(y)]);
        let stated = points.iter().map(|[x, y]| pair(*x, *y)).collect::<UiAssemblyResult<Vec<_>>>()?;
        let labels = ui_value_map([
            ("plot", ui_value_text(self.labels.curve_plot.as_str())?),
            ("point", ui_value_text(self.labels.curve_plot_point.as_str())?),
            ("instructions", ui_value_text(self.labels.curve_plot_instructions.as_str())?),
        ])?;
        let props = ui_value_map([
            ("points", ui_value_list(stated)?),
            ("domain", ui_value_map([("x", pair(0, 255)?), ("y", pair(0, 255)?)])?),
            ("step", ui_value_number(1)),
            ("interpolation", ui_value_text("monotone")?),
            ("minimumPoints", ui_value_number(2)),
            ("maximumPoints", ui_value_number(16)),
            ("disabled", ui_value_bool(!self.enabled)),
            ("hostContentHeight", ui_value_number(224)),
            ("labels", labels),
        ])?;
        let (action, args) = (self.bind)("points", None)?;
        let control = ui::extension(text(POINT_PLOT_EXTENSION_ID)?)
            .props(props)
            .try_id(format!("{}.plot.input", self.prefix))
            .map_err(|_| capacity())?
            .try_label(self.labels.curve_plot.as_str())
            .map_err(|_| capacity())?
            .try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?)
            .map_err(|_| capacity())?
            .try_build()
            .map_err(|_| capacity())?;
        row(&format!("{}.plot", self.prefix), self.labels.curve_plot.as_str(), vec![control])
    }

    /// 📈️ The curve as a list of points: one row per point with its input, output and remove button, then one add row.
    fn points(&self, rows: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
        let points = curve_points(self.value("points").as_ref());
        if !(self.mixed)("points") {
            rows.push(self.plot(&points)?);
        }
        for (index, [input, output]) in points.iter().enumerate() {
            let number = (index + 1).to_string();
            let minimum = index.checked_sub(1).map_or(0, |previous| points[previous][0].saturating_add(1));
            let maximum = points.get(index + 1).map_or(255, |next| next[0].saturating_sub(1));
            let title = self.labels.curve_point.fill(&[("number", number.as_str())]).into_string();
            let input_label = format!("{title}: {}", self.labels.point_input.as_str());
            let output_label = format!("{title}: {}", self.labels.point_output.as_str());
            let mut fields = vec![
                self.field(&format!("points.{index}.0"), &input_label, f64::from(*input), f64::from(minimum), f64::from(maximum), 1.0)?,
                self.field(&format!("points.{index}.1"), &output_label, f64::from(*output), 0.0, 255.0, 1.0)?,
            ];
            if let Some(next) = without_point(&points, index) {
                let label = self.labels.remove_point.fill(&[("number", number.as_str())]).into_string();
                fields.push(self.remove_button(&format!("{}.point-{index}.remove", self.prefix), &label, &next)?);
            }
            rows.push(row(&format!("{}.point-{index}", self.prefix), &title, fields)?);
        }
        if let Some(next) = with_added_point(&points) {
            rows.push(ui::tree_item(ui_label(self.labels.add_point.as_str())?).try_id(format!("{}.add-point", self.prefix)).map_err(|_| capacity())?.disabled(!self.enabled).target(activation_target(self.write_points(&next)?)?).try_build().map_err(|_| capacity())?);
        }
        Ok(())
    }

    /// 🧱️ Every parameter of the kind, in schema order.
    pub(super) fn rows(&self) -> UiAssemblyResult<Vec<BuiltNode>> {
        let mut rows = Vec::new();
        for name in adjustment_parameter_names(self.kind) {
            let Some(control) = parameter_control(self.kind, name) else { continue };
            let label = parameter_label(self.kind, name, self.labels);
            let id = format!("{}.{name}", self.prefix);
            match control {
                ParameterControl::Integer { minimum, maximum } => {
                    let minimum = if *name == "inputWhite" { self.number("inputBlack") as i64 + 1 } else { minimum };
                    let maximum = if *name == "inputBlack" { self.number("inputWhite") as i64 - 1 } else { maximum };
                    rows.push(row(&id, label.as_str(), vec![self.field(name, label.as_str(), self.number(name), minimum as f64, maximum as f64, 1.0)?])?);
                }
                ParameterControl::Percent => {
                    let label = format!("{} (%)", label.as_str());
                    let percent = (self.number(name) * 10_000.0).round() / 100.0;
                    rows.push(row(&id, &label, vec![self.field(&format!("{name}.percent"), &label, percent, -100.0, 100.0, 1.0)?])?);
                }
                ParameterControl::Choice(choices) => rows.push(row(&id, label.as_str(), vec![self.choice(name, label.as_str(), choices)?])?),
                ParameterControl::Flag => rows.push(row(&id, label.as_str(), vec![self.flag(name, label.as_str())?])?),
                ParameterControl::Balance => {
                    let values = self.value(name);
                    for (index, channel) in [self.labels.red, self.labels.green, self.labels.blue].into_iter().enumerate() {
                        let title = self.labels.of_channel.fill(&[("name", label.as_str()), ("channel", channel.as_str())]).into_string();
                        let value = values.as_ref().and_then(DslValue::as_array).and_then(|items| items.get(index)).and_then(DslValue::as_f64).unwrap_or(0.0);
                        rows.push(row(&format!("{id}-{index}"), &title, vec![self.field(&format!("{name}.{index}"), &title, value, -100.0, 100.0, 1.0)?])?);
                    }
                }
                ParameterControl::Points => self.points(&mut rows)?,
                ParameterControl::File => rows.push(row(&id, label.as_str(), vec![self.file(name)?])?),
            }
        }
        Ok(rows)
    }
}

/// 🖼️ The decoded image of a pixel layer.
pub(super) fn layer_image(document: &RasterDocument, layer: &RasterLayerNode) -> Option<std::sync::Arc<SemioImageSnapshot>> {
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = layer else { return None };
    document.assets.get(key)?.local_owner::<SemioImageSnapshot>()
}

/// ⬇️ The nearest pixel layer under `id` in its own stack (stacks run bottom to top).
pub(super) fn pixels_below<'a>(layers: &'a [RasterLayerNode], id: &str) -> Option<&'a RasterLayerNode> {
    if let Some(index) = layers.iter().position(|layer| layer_node_id(layer) == id) {
        return layers[..index].iter().rev().find(|layer| matches!(layer, RasterLayerNode::Pixel { .. }));
    }
    layers.iter().find_map(|layer| match layer {
        RasterLayerNode::Group { children, .. } => pixels_below(children, id),
        _ => None,
    })
}

/// 📊️ The histogram of an image as a text row, scanned in bounded steps.
pub(super) fn histogram_row(id: &str, image: &SemioImageSnapshot, channel: &str, labels: &RasterPlayLabels) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some(frame) = image.frames.first() else { return Ok(None) };
    let mut scan = HistogramScan::new(channel, frame.rgba8.len() / 4);
    while !scan.step(&frame.rgba8, HISTOGRAM_STEP) {}
    let Some(mean) = scan.mean() else { return Ok(None) };
    let title = labels.histogram_mean.fill(&[("mean", format!("{mean:.0}").as_str())]).into_string();
    Ok(Some(ui::tree_item(ui_label(&title)?).try_id(id).map_err(|_| capacity())?.description(text(&scan.sparkline(HISTOGRAM_COLUMNS))?).try_build().map_err(|_| capacity())?))
}
