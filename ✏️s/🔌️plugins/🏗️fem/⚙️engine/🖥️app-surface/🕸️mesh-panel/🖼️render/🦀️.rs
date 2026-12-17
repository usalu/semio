//! 🖼️ The shared builder of the FEM mesh panel and of the solver rows: every row is a schema-ranged control bound to the command that owns its field, with the range and the default written beside it and a validation error where the stored value leaves the range.
//!
//! 🔗️ Mesh rows bind `setMeshSettings` with `{field}`, the local size list binds `patchMeshSize`, `addMeshSize` and `removeMeshSize`, and the solver rows bind `setAnalysisSettings` with `{field, windowId}`; the host merges a control's own scalar under `value`.

use super::mesh_panel_labels::FemMeshLabels;
use super::mesh_panel_model::{AdaptiveHistoryView, AdaptiveStopView, MeshPanelModel, MeshReportView, MeshSettingsView, MeshSizeView, MeshTargetChoices, MeshTargetKind, SingularityKindView, SolverSettingsView};
use super::mesh_panel_spec::{self as spec, number_text, NumberSpec};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind, Trigger};
use semio_plugin::{ui_node_list, ActionId, BuiltNode, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText, UiValue, REFERENCE_SELECT_ITEMS_MAX};
use semio_ui_contract as ui;
use semio_ui_contract::UI_DOCUMENT_NODES;

//#region 🔖️Context
/// 🎛️ Mints one controller action for a control binding; each FEM app supplies its own controller id.
pub type MintAction<'a> = &'a dyn Fn(&str, UiValue) -> UiAssemblyResult<(ActionId, Option<UiValue>)>;

/// 🧰️ What one render needs besides the data: the row id prefix, the labels, the action mint and the window tag the results panel's solver rows carry.
#[derive(Clone, Copy)]
pub struct MeshPanelContext<'a> {
    pub prefix: &'a str,
    pub labels: &'a FemMeshLabels,
    pub mint: MintAction<'a>,
    pub window_id: Option<&'a str>,
}
//#endregion 🔖️Context

//#region 🔖️Admission
fn fault(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "fem mesh panel admission failed")
}

fn text(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(|| fault("ui.text"))
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<ui::Label> {
    ui::Label::try_from(value.as_ref()).map_err(|_| fault("ui.label"))
}

fn args(pairs: Vec<(&str, UiValue)>, window_id: Option<&str>) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| fault("ui.value.map"))?;
    for (key, value) in pairs {
        map.push(key.to_owned(), value).map_err(|_| fault("ui.value.map.entry"))?;
    }
    if let Some(window_id) = window_id {
        map.push("windowId".to_owned(), UiValue::Text(text(window_id)?)).map_err(|_| fault("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

fn word(value: &str) -> UiAssemblyResult<UiValue> {
    Ok(UiValue::Text(text(value)?))
}

fn bind<B: HasBase>(context: &MeshPanelContext<'_>, builder: B, trigger: Trigger, action: &str, arguments: UiValue) -> UiAssemblyResult<B> {
    let (action, arguments) = (context.mint)(action, arguments)?;
    match arguments {
        Some(arguments) => builder.try_on_with(trigger, action, arguments).map_err(|_| fault("ui.control.binding")),
        None => builder.try_on(trigger, action).map_err(|_| fault("ui.control.binding")),
    }
}
//#endregion 🔖️Admission

//#region 🔖️Rows
fn field_row(id: &str, title: &str, description: Option<String>, error: Option<String>, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let mut field = ui::field(label(title)?);
    if let Some(description) = description {
        field = field.description(text(description)?);
    }
    if let Some(error) = error {
        field = field.error(text(error)?);
    }
    field.try_id(id).map_err(|_| fault("ui.field.id"))?.try_child(control).map_err(|_| fault("ui.field.child"))?.try_build().map_err(|_| fault("ui.field"))
}

fn text_row(id: &str, title: &str, value: &str) -> UiAssemblyResult<BuiltNode> {
    let body = ui::text(label(value)?).try_id(format!("{id}.value")).map_err(|_| fault("ui.text.id"))?.try_build().map_err(|_| fault("ui.text"))?;
    field_row(id, title, None, None, body)
}

fn warning_row(id: &str, title: &str, message: &str) -> UiAssemblyResult<BuiltNode> {
    let body = ui::text(label(message)?).try_id(format!("{id}.value")).map_err(|_| fault("ui.text.id"))?.try_build().map_err(|_| fault("ui.text"))?;
    field_row(id, title, None, Some(message.to_owned()), body)
}

fn section(id: &str, title: &str, rows: Vec<UiAssemblyResult<BuiltNode>>) -> UiAssemblyResult<BuiltNode> {
    ui::section(label(title)?).try_id(id).map_err(|_| fault("ui.section.id"))?.default_open(true).try_children(ui_node_list(rows)?).map_err(|_| fault("ui.section.children")).and_then(|section| section.try_build().map_err(|_| fault("ui.section")))
}

/// 🧱️ A titled group of rows that may sit inside a section: the owned UI graph forbids a section in a section (`sectionNested`), so nested blocks are a column led by a level-4 heading.
fn group(id: &str, title: &str, rows: Vec<UiAssemblyResult<BuiltNode>>) -> UiAssemblyResult<BuiltNode> {
    let heading = ui::heading(label(title)?, 4).try_id(format!("{id}.title")).map_err(|_| fault("ui.heading.id"))?.try_build().map_err(|_| fault("ui.heading"))?;
    let children = std::iter::once(Ok(heading)).chain(rows).collect::<Vec<_>>();
    ui::column().try_id(id).map_err(|_| fault("ui.group.id"))?.try_children(ui_node_list(children)?).map_err(|_| fault("ui.group.children")).and_then(|group| group.try_build().map_err(|_| fault("ui.group")))
}

fn description_of(context: &MeshPanelContext<'_>, spec: &NumberSpec) -> String {
    let labels = context.labels;
    let default = spec.default_text().unwrap_or_else(|| labels.automatic.as_str().to_owned());
    format!("{} {}. {} {}.", labels.value_range.as_str(), spec.range_text(), labels.default_value.as_str(), default)
}

fn error_of(context: &MeshPanelContext<'_>, spec: &NumberSpec, value: Option<f64>) -> Option<String> {
    value.filter(|value| !spec.admits(*value)).map(|_| format!("{} {}", context.labels.invalid_value.as_str(), spec.range_text()))
}

fn number_input(context: &MeshPanelContext<'_>, id: &str, spec: &NumberSpec, value: Option<f64>, accessible: &str, action: &str, arguments: UiValue) -> UiAssemblyResult<BuiltNode> {
    let control = ui::input(InputKind::Number).value(text(value.map(number_text).unwrap_or_default())?).step(spec.step).commit(text("blur")?);
    let control = if spec.min.is_finite() && !spec.min_open { control.min(spec.min) } else { control };
    let control = if spec.max.is_finite() && !spec.max_open { control.max(spec.max) } else { control };
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.input.id"))?, Trigger::Commit, action, arguments)?;
    let mut built = control.try_build().map_err(|_| fault("ui.input"))?;
    built.accessibility.label = Some(label(accessible)?);
    Ok(built)
}

fn mesh_number_row(context: &MeshPanelContext<'_>, id_suffix: &str, title: &str, spec: &NumberSpec, value: Option<f64>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.{id_suffix}", context.prefix);
    let control = number_input(context, &id, spec, value, title, "setMeshSettings", args(vec![("field", word(spec.field)?)], context.window_id)?)?;
    field_row(&id, title, Some(description_of(context, spec)), error_of(context, spec, value), control)
}

fn choice_control(context: &MeshPanelContext<'_>, id: &str, value: &str, options: &[(String, String)], accessible: &str, action: &str, arguments: UiValue) -> UiAssemblyResult<BuiltNode> {
    let mut control = ui::select(text(value)?);
    for (option, option_label) in options {
        control = control.try_item(text(option)?, label(option_label)?).map_err(|_| fault("ui.select.item"))?;
    }
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.select.id"))?, Trigger::Change, action, arguments)?;
    let mut built = control.try_build().map_err(|_| fault("ui.select"))?;
    built.accessibility.label = Some(label(accessible)?);
    Ok(built)
}

fn mesh_choice_row(context: &MeshPanelContext<'_>, id_suffix: &str, title: &str, field: &str, value: &str, options: &[(String, String)], default: &str) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.{id_suffix}", context.prefix);
    let control = choice_control(context, &id, value, options, title, "setMeshSettings", args(vec![("field", word(field)?)], context.window_id)?)?;
    field_row(&id, title, Some(format!("{} {}.", context.labels.default_value.as_str(), default)), None, control)
}

fn mesh_toggle_row(context: &MeshPanelContext<'_>, id_suffix: &str, title: &str, field: &str, value: bool, default: bool) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.{id_suffix}", context.prefix);
    let control = ui::toggle(value).text(label(title)?);
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.toggle.id"))?, Trigger::Change, "setMeshSettings", args(vec![("field", word(field)?)], context.window_id)?)?;
    let mut built = control.try_build().map_err(|_| fault("ui.toggle"))?;
    built.accessibility.label = Some(label(title)?);
    field_row(&id, title, Some(format!("{} {}.", context.labels.default_value.as_str(), if default { context.labels.adaptive_enabled.as_str() } else { context.labels.mode_off.as_str() })), None, built)
}

fn order_options(context: &MeshPanelContext<'_>, orders: &[&'static str]) -> Vec<(String, String)> {
    let labels = context.labels;
    orders.iter().map(|key| ((*key).to_owned(), (if *key == "quadratic" { labels.order_quadratic.as_str() } else { labels.order_linear.as_str() }).to_owned())).collect()
}

fn mode_options(context: &MeshPanelContext<'_>) -> Vec<(String, String)> {
    let labels = context.labels;
    vec![("off".into(), labels.mode_off.as_str().into()), ("detect".into(), labels.mode_detect.as_str().into()), ("refine".into(), labels.mode_refine.as_str().into())]
}

fn kind_label<'a>(labels: &'a FemMeshLabels, kind: MeshTargetKind) -> &'a str {
    match kind {
        MeshTargetKind::Node => labels.kind_node.as_str(),
        MeshTargetKind::Element => labels.kind_element.as_str(),
        MeshTargetKind::Region => labels.kind_region.as_str(),
        MeshTargetKind::Solid => labels.kind_solid.as_str(),
        MeshTargetKind::Point => labels.kind_point.as_str(),
    }
}

fn add_label<'a>(labels: &'a FemMeshLabels, kind: MeshTargetKind) -> &'a str {
    match kind {
        MeshTargetKind::Node => labels.add_node_size.as_str(),
        MeshTargetKind::Element => labels.add_element_size.as_str(),
        MeshTargetKind::Region => labels.add_region_size.as_str(),
        MeshTargetKind::Solid => labels.add_solid_size.as_str(),
        MeshTargetKind::Point => labels.add_point_size.as_str(),
    }
}
//#endregion 🔖️Rows

//#region 🔖️Settings
fn settings_rows(context: &MeshPanelContext<'_>, model: &MeshPanelModel) -> Vec<UiAssemblyResult<BuiltNode>> {
    let (labels, view): (&FemMeshLabels, &MeshSettingsView) = (context.labels, &model.settings);
    let mut rows = Vec::new();
    if let Some(message) = &model.violation {
        rows.push(warning_row(&format!("{}.violation", context.prefix), labels.settings_invalid.as_str(), message));
    }
    rows.push(mesh_choice_row(context, "order", labels.element_order.as_str(), "order", &view.order, &order_options(context, &model.orders), labels.order_linear.as_str()));
    rows.push(mesh_number_row(context, "size", labels.global_size.as_str(), &spec::GLOBAL_SIZE, view.size));
    rows.push(mesh_number_row(context, "min-size", labels.min_size.as_str(), &spec::MIN_SIZE, Some(view.min_size)));
    rows.push(mesh_number_row(context, "max-size", labels.max_size.as_str(), &spec::MAX_SIZE, Some(view.max_size)));
    rows.push(mesh_number_row(context, "growth-rate", labels.growth_rate.as_str(), &spec::GROWTH_RATE, Some(view.growth_rate)));
    rows.push(mesh_number_row(context, "min-angle", labels.min_angle.as_str(), &spec::MIN_ANGLE, Some(view.min_angle)));
    rows.push(mesh_number_row(context, "max-elements", labels.max_elements.as_str(), &spec::MAX_ELEMENTS, Some(view.max_elements as f64)));
    rows.push(mesh_number_row(context, "smoothing", labels.smoothing_iterations.as_str(), &spec::SMOOTHING_ITERATIONS, Some(f64::from(view.smoothing_iterations))));
    rows
}

fn singularity_rows(context: &MeshPanelContext<'_>, view: &MeshSettingsView) -> Vec<UiAssemblyResult<BuiltNode>> {
    let labels = context.labels;
    vec![
        mesh_choice_row(context, "singularity-mode", labels.singularity_mode.as_str(), "singularities.mode", &view.singularity_mode, &mode_options(context), labels.mode_refine.as_str()),
        mesh_number_row(context, "corner-angle", labels.corner_angle.as_str(), &spec::CORNER_ANGLE, Some(view.corner_angle)),
        mesh_number_row(context, "size-ratio", labels.size_ratio.as_str(), &spec::SIZE_RATIO, Some(view.size_ratio)),
        mesh_number_row(context, "singularity-radius", labels.refinement_radius.as_str(), &spec::SINGULARITY_RADIUS, view.singularity_radius),
        mesh_toggle_row(context, "point-loads", labels.point_loads.as_str(), "singularities.pointLoads", view.point_loads, true),
        mesh_toggle_row(context, "point-supports", labels.point_supports.as_str(), "singularities.pointSupports", view.point_supports, true),
    ]
}

fn adaptive_rows(context: &MeshPanelContext<'_>, view: &MeshSettingsView) -> Vec<UiAssemblyResult<BuiltNode>> {
    let labels = context.labels;
    vec![
        mesh_toggle_row(context, "adaptive-enabled", labels.adaptive_enabled.as_str(), "adaptive.enabled", view.adaptive_enabled, false),
        mesh_number_row(context, "target-error", labels.target_error.as_str(), &spec::TARGET_ERROR, Some(view.target_error)),
        mesh_number_row(context, "adaptive-iterations", labels.adaptive_iterations.as_str(), &spec::ADAPTIVE_ITERATIONS, Some(f64::from(view.adaptive_iterations))),
        mesh_number_row(context, "singular-reach", labels.singular_reach.as_str(), &spec::SINGULAR_REACH, Some(view.singular_reach)),
        mesh_number_row(context, "pass-growth", labels.pass_growth.as_str(), &spec::PASS_GROWTH, Some(view.pass_growth)),
    ]
}
//#endregion 🔖️Settings

//#region 🔖️Sizes
fn patch_args(size_id: &str, field: &str) -> UiAssemblyResult<UiValue> {
    args(vec![("field", word(field)?), ("id", word(size_id)?)], None)
}

fn size_number_row(context: &MeshPanelContext<'_>, size: &MeshSizeView, suffix: &str, title: &str, spec: &NumberSpec, field: &str, value: Option<f64>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.{suffix}", context.prefix, size.id);
    let control = number_input(context, &id, spec, value, title, "patchMeshSize", patch_args(&size.id, field)?)?;
    let bounded = spec.min.is_finite() || spec.max.is_finite();
    field_row(&id, title, bounded.then(|| description_of(context, spec)), error_of(context, spec, value), control)
}

fn coordinate_spec(field: &'static str) -> NumberSpec {
    NumberSpec { field, min: f64::NEG_INFINITY, max: f64::INFINITY, min_open: true, max_open: true, step: 0.1, default: None, whole: false }
}

fn target_id_row(context: &MeshPanelContext<'_>, size: &MeshSizeView, choices: Option<&MeshTargetChoices>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.target-id", context.prefix, size.id);
    let title = context.labels.target_id.as_str();
    let options = choices.map(|choices| choices.options.clone()).unwrap_or_default();
    if options.len() <= REFERENCE_SELECT_ITEMS_MAX && !options.is_empty() {
        let mut options = options;
        if !options.iter().any(|(option, _)| *option == size.target_id) {
            options.insert(0, (size.target_id.clone(), size.target_id.clone()));
        }
        let control = choice_control(context, &id, &size.target_id, &options, title, "patchMeshSize", patch_args(&size.id, "targetId")?)?;
        return field_row(&id, title, None, None, control);
    }
    let control = ui::input(InputKind::Text).value(text(&size.target_id)?).commit(text("blur")?);
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.input.id"))?, Trigger::Commit, "patchMeshSize", patch_args(&size.id, "targetId")?)?;
    let mut built = control.try_build().map_err(|_| fault("ui.input"))?;
    built.accessibility.label = Some(label(title)?);
    field_row(&id, title, None, None, built)
}

fn remove_button(context: &MeshPanelContext<'_>, size: &MeshSizeView) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.remove", context.prefix, size.id);
    let control = ui::button(label(context.labels.remove_size.as_str())?).icon(text("trash")?);
    let control = bind(context, control.try_id(&id).map_err(|_| fault("ui.button.id"))?, Trigger::Activate, "removeMeshSize", args(vec![("id", word(&size.id)?)], None)?)?;
    control.try_build().map_err(|_| fault("ui.button"))
}

fn size_section(context: &MeshPanelContext<'_>, model: &MeshPanelModel, size: &MeshSizeView) -> UiAssemblyResult<BuiltNode> {
    let labels = context.labels;
    let kinds: Vec<(String, String)> = model.targets.iter().map(|choices| (choices.kind.key().to_owned(), kind_label(labels, choices.kind).to_owned())).collect();
    let kind_id = format!("{}.size.{}.kind", context.prefix, size.id);
    let kind_control = choice_control(context, &kind_id, size.kind.key(), &kinds, labels.target_kind.as_str(), "patchMeshSize", patch_args(&size.id, "targetKind")?)?;
    let mut rows = vec![field_row(&kind_id, labels.target_kind.as_str(), None, None, kind_control)];
    if size.kind == MeshTargetKind::Point {
        for (axis, (suffix, title, field)) in [("x", labels.coord_x.as_str(), "x"), ("y", labels.coord_y.as_str(), "y"), ("z", labels.coord_z.as_str(), "z")].into_iter().enumerate().take(model.point_dimension) {
            rows.push(size_number_row(context, size, suffix, title, &coordinate_spec(field), field, size.at.get(axis).copied()));
        }
    } else {
        rows.push(target_id_row(context, size, model.targets.iter().find(|choices| choices.kind == size.kind)));
    }
    rows.push(size_number_row(context, size, "size", labels.size_value.as_str(), &spec::LOCAL_SIZE, "size", Some(size.size)));
    rows.push(size_number_row(context, size, "radius", labels.size_radius.as_str(), &spec::LOCAL_RADIUS, "radius", size.radius));
    rows.push(remove_button(context, size));
    let title = format!("{} ({})", size.id, kind_label(labels, size.kind));
    group(&format!("{}.size.{}", context.prefix, size.id), &title, rows)
}

fn add_button(context: &MeshPanelContext<'_>, model: &MeshPanelModel, choices: &MeshTargetChoices) -> UiAssemblyResult<BuiltNode> {
    let labels = context.labels;
    let id = format!("{}.add.{}", context.prefix, choices.kind.key());
    let target = choices.options.first().map(|(option, _)| option.clone());
    let mut pairs = vec![("size", UiValue::Number(model.default_size)), ("targetKind", word(choices.kind.key())?)];
    if choices.kind == MeshTargetKind::Point {
        pairs.extend([("x", UiValue::Number(0.0)), ("y", UiValue::Number(0.0))]);
        if model.point_dimension > 2 {
            pairs.push(("z", UiValue::Number(0.0)));
        }
    } else if let Some(target) = &target {
        pairs.push(("targetId", word(target)?));
    }
    let attachable = choices.kind == MeshTargetKind::Point || target.is_some();
    let control = ui::button(label(add_label(labels, choices.kind))?).icon(text("plus")?).disabled(!attachable);
    let control = if attachable { control } else { control.try_describe(labels.no_target.as_str()).map_err(|_| fault("ui.button.description"))? };
    let control = bind(context, control.try_id(&id).map_err(|_| fault("ui.button.id"))?, Trigger::Activate, "addMeshSize", args(pairs, None)?)?;
    control.try_build().map_err(|_| fault("ui.button"))
}

fn size_rows(context: &MeshPanelContext<'_>, model: &MeshPanelModel) -> Vec<UiAssemblyResult<BuiltNode>> {
    let mut rows: Vec<UiAssemblyResult<BuiltNode>> = Vec::new();
    if model.sizes.is_empty() {
        rows.push(text_row(&format!("{}.sizes.empty", context.prefix), context.labels.mesh_sizes.as_str(), context.labels.no_sizes.as_str()));
    }
    rows.extend(model.sizes.iter().map(|size| size_section(context, model, size)));
    rows.extend(model.targets.iter().map(|choices| add_button(context, model, choices)));
    rows
}
//#endregion 🔖️Sizes

//#region 🔖️Quality
fn number_cell(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON { format!("{value:.0}") } else { format!("{value:.3}") }
}

fn singularity_title(labels: &FemMeshLabels, kind: SingularityKindView) -> String {
    match kind {
        SingularityKindView::ReentrantCorner { angle_deg } => format!("{} ({}\u{b0})", labels.singularity_corner.as_str(), number_cell(angle_deg)),
        SingularityKindView::PointLoad => labels.singularity_load.as_str().to_owned(),
        SingularityKindView::PointSupport => labels.singularity_support.as_str().to_owned(),
    }
}

fn report_section(context: &MeshPanelContext<'_>, report: &MeshReportView) -> UiAssemblyResult<BuiltNode> {
    let (labels, base) = (context.labels, format!("{}.report.{}", context.prefix, report.owner_id));
    let mut rows = Vec::new();
    if report.truncated {
        rows.push(warning_row(&format!("{base}.truncated"), labels.mesh_quality.as_str(), labels.truncated_warning.as_str()));
    }
    rows.push(text_row(&format!("{base}.elements"), labels.quality_elements.as_str(), &report.elements.to_string()));
    rows.push(text_row(&format!("{base}.nodes"), labels.quality_nodes.as_str(), &report.nodes.to_string()));
    rows.push(text_row(&format!("{base}.min-angle"), labels.smallest_angle.as_str(), &format!("{}\u{b0}", number_cell(report.min_angle_deg))));
    rows.push(text_row(&format!("{base}.max-angle"), labels.largest_angle.as_str(), &format!("{}\u{b0}", number_cell(report.max_angle_deg))));
    rows.push(text_row(&format!("{base}.max-aspect"), labels.max_aspect.as_str(), &number_cell(report.max_aspect_ratio)));
    rows.push(text_row(&format!("{base}.edges"), labels.edge_range.as_str(), &format!("{} \u{2013} {}", number_cell(report.min_edge), number_cell(report.max_edge))));
    if let Some(error) = report.error_estimate {
        rows.push(text_row(&format!("{base}.error-estimate"), labels.error_estimate.as_str(), &format!("{} %", number_cell(error))));
    }
    for (bucket, count) in report.angle_histogram.iter().enumerate().filter(|(_, count)| **count > 0) {
        let (low, high) = (bucket as f64 * report.bucket_deg, (bucket + 1) as f64 * report.bucket_deg);
        rows.push(text_row(&format!("{base}.histogram.{bucket}"), &format!("{} {}\u{2013}{}\u{b0}", labels.angle_histogram.as_str(), number_cell(low), number_cell(high)), &count.to_string()));
    }
    if report.singularities.is_empty() {
        rows.push(text_row(&format!("{base}.singularities"), labels.singularity_list.as_str(), labels.no_singularities.as_str()));
    }
    for (index, singularity) in report.singularities.iter().enumerate() {
        let place = format!("({}, {})  {} {}", number_cell(singularity.at[0]), number_cell(singularity.at[1]), labels.size_value.as_str(), number_cell(singularity.size));
        rows.push(text_row(&format!("{base}.singularity.{index}"), &singularity_title(labels, singularity.kind), &place));
    }
    group(&base, &format!("{} {}", labels.report_of.as_str(), report.owner_id), rows)
}

/// 🧮️ Nodes one field row costs: the field and its control.
const ROW_NODES: usize = 2;

/// 🧮️ Nodes the hosting panel adds around the rendered column, kept free so the document never reaches its limit.
const WRAPPER_NODES: usize = 4;

/// 🧮️ Nodes of one mesh-quality report group: the column and its heading plus one row per readout.
pub fn report_nodes(report: &MeshReportView) -> usize {
    let histogram = report.angle_histogram.iter().filter(|count| **count > 0).count();
    let rows = usize::from(report.truncated) + 6 + usize::from(report.error_estimate.is_some()) + histogram + report.singularities.len().max(1);
    2 + ROW_NODES * rows
}

/// 🧮️ Nodes of the adaptive history group: the column and its heading plus target, one row per pass and the stop reason.
pub fn adaptive_history_nodes(history: &AdaptiveHistoryView) -> usize {
    2 + ROW_NODES * (2 + history.passes.len())
}

/// 🧮️ Nodes of one local size group: the column and its heading, the kind and target rows (a point has one row per axis), size, radius and the remove button.
pub fn size_group_nodes(model: &MeshPanelModel, size: &MeshSizeView) -> usize {
    let target_rows = if size.kind == MeshTargetKind::Point { model.point_dimension } else { 1 };
    2 + ROW_NODES * (1 + target_rows + 2) + 1
}

/// 🧮️ Nodes everything but the quality reports takes: the root column, five sections, the settings, singularity, adaptive and size rows and the quality fallback.
fn fixed_nodes(model: &MeshPanelModel) -> usize {
    let settings = 8 + usize::from(model.violation.is_some());
    let empty_sizes = if model.sizes.is_empty() { ROW_NODES } else { 0 };
    let sizes = empty_sizes + model.sizes.iter().map(|size| size_group_nodes(model, size)).sum::<usize>() + model.targets.len();
    let adaptive = model.adaptive.as_ref().map_or(0, adaptive_history_nodes);
    WRAPPER_NODES + 1 + 5 + ROW_NODES * (settings + 6 + 3) + sizes + adaptive
}

/// 📏️ How many leading costs fit under the document node limit beside `fixed` nodes, keeping one row free for the notice that more exist.
pub fn fit_count(fixed: usize, costs: &[usize]) -> usize {
    let mut used = fixed;
    let mut fit = 0;
    for cost in costs {
        let reserve = if fit + 1 < costs.len() { ROW_NODES } else { 0 };
        if used + cost + reserve > UI_DOCUMENT_NODES {
            break;
        }
        used += cost;
        fit += 1;
    }
    fit
}

fn quality_rows(context: &MeshPanelContext<'_>, model: &MeshPanelModel) -> Vec<UiAssemblyResult<BuiltNode>> {
    if model.reports.is_empty() {
        return vec![text_row(&format!("{}.report.empty", context.prefix), context.labels.mesh_quality.as_str(), context.labels.no_report.as_str())];
    }
    let costs: Vec<usize> = model.reports.iter().map(report_nodes).collect();
    let fit = fit_count(fixed_nodes(model), &costs);
    let mut rows: Vec<UiAssemblyResult<BuiltNode>> = model.reports.iter().take(fit).map(|report| report_section(context, report)).collect();
    if fit < model.reports.len() {
        rows.push(text_row(&format!("{}.report.hidden", context.prefix), context.labels.reports_hidden.as_str(), &(model.reports.len() - fit).to_string()));
    }
    rows
}

/// 🪜️ The error history of the adaptive loop: the target, one row per finished pass (elements and error) and why the loop ended (or that it still runs).
fn adaptive_history_section(context: &MeshPanelContext<'_>, history: &AdaptiveHistoryView) -> UiAssemblyResult<BuiltNode> {
    let (labels, base) = (context.labels, format!("{}.adaptive-history", context.prefix));
    let mut rows = vec![text_row(&format!("{base}.target"), labels.adaptive_target.as_str(), &format!("{} %", number_cell(history.target_percent)))];
    for pass in &history.passes {
        rows.push(text_row(&format!("{base}.pass.{}", pass.iteration), &format!("{} {}/{}", labels.adaptive_pass.as_str(), pass.iteration, history.iteration_limit), &format!("{} {}: {} %", pass.elements, labels.adaptive_pass_value.as_str(), number_cell((pass.error_percent * 100.0).round() / 100.0))));
    }
    let stop = match history.stop {
        None => labels.adaptive_running.as_str(),
        Some(AdaptiveStopView::Converged) => labels.stop_converged.as_str(),
        Some(AdaptiveStopView::MaxIterations) => labels.stop_max_iterations.as_str(),
        Some(AdaptiveStopView::MaxElements) => labels.stop_max_elements.as_str(),
        Some(AdaptiveStopView::NoRefinement) => labels.stop_no_refinement.as_str(),
    };
    rows.push(text_row(&format!("{base}.stop"), labels.adaptive_stop.as_str(), stop));
    group(&base, labels.adaptive_passes.as_str(), rows)
}
//#endregion 🔖️Quality

//#region 🔖️Render
/// 🕸️ The whole mesh panel: settings, singularities, adaptive refinement, local sizes and the mesh-quality readout.
pub fn render_mesh_panel(context: &MeshPanelContext<'_>, model: &MeshPanelModel) -> UiAssemblyResult<BuiltNode> {
    let labels = context.labels;
    let prefix = context.prefix;
    ui::column()
        .try_id(prefix)
        .map_err(|_| fault("ui.column.id"))?
        .try_children(ui_node_list([
            section(&format!("{prefix}.settings"), labels.mesh_settings.as_str(), settings_rows(context, model)),
            section(&format!("{prefix}.singularities"), labels.mesh_singularities.as_str(), singularity_rows(context, &model.settings)),
            section(&format!("{prefix}.adaptive"), labels.mesh_adaptive.as_str(), adaptive_rows(context, &model.settings)),
            section(&format!("{prefix}.sizes"), labels.mesh_sizes.as_str(), size_rows(context, model)),
            section(&format!("{prefix}.quality"), labels.mesh_quality.as_str(), quality_rows(context, model).into_iter().chain(model.adaptive.iter().map(|history| adaptive_history_section(context, history))).collect()),
        ])?)
        .map_err(|_| fault("ui.column.children"))?
        .try_build()
        .map_err(|_| fault("ui.column"))
}

/// 🧮️ The solver rows of the results panel's Analysis section. The iterative controls (tolerance, iteration limit, preconditioner) show only for the iterative solver; the residual limit gates every solve, and the eigenvalue rows serve modal and buckling.
pub fn solver_rows(context: &MeshPanelContext<'_>, view: &SolverSettingsView) -> Vec<UiAssemblyResult<BuiltNode>> {
    let labels = context.labels;
    let prefix = context.prefix;
    let numeric = |suffix: &str, title: &str, spec: &NumberSpec, value: f64| -> UiAssemblyResult<BuiltNode> {
        let id = format!("{prefix}.{suffix}");
        let control = number_input(context, &id, spec, Some(value), title, "setAnalysisSettings", args(vec![("field", word(spec.field)?)], context.window_id)?)?;
        field_row(&id, title, Some(description_of(context, spec)), error_of(context, spec, Some(value)), control)
    };
    let choice = |suffix: &str, title: &str, field: &str, value: &str, options: Vec<(String, String)>, default: &str| -> UiAssemblyResult<BuiltNode> {
        let id = format!("{prefix}.{suffix}");
        let control = choice_control(context, &id, value, &options, title, "setAnalysisSettings", args(vec![("field", word(field)?)], context.window_id)?)?;
        field_row(&id, title, Some(format!("{} {}.", labels.default_value.as_str(), default)), None, control)
    };
    let mut rows = Vec::new();
    rows.push(choice("solver", labels.solver.as_str(), "solver", &view.solver, vec![("direct".into(), labels.solver_direct.as_str().into()), ("iterative".into(), labels.solver_iterative.as_str().into())], labels.solver_direct.as_str()));
    if view.solver == "iterative" {
        rows.push(numeric("tolerance", labels.tolerance.as_str(), &spec::TOLERANCE, view.tolerance));
        rows.push(numeric("solver-iterations", labels.solver_iterations.as_str(), &spec::SOLVER_ITERATIONS, view.max_iterations as f64));
        rows.push(choice("preconditioner", labels.preconditioner.as_str(), "preconditioner", &view.preconditioner, vec![("jacobi".into(), labels.precond_jacobi.as_str().into()), ("ssor".into(), labels.precond_ssor.as_str().into())], labels.precond_ssor.as_str()));
    }
    rows.push(numeric("residual-limit", labels.residual_limit.as_str(), &spec::RESIDUAL_LIMIT, view.residual_limit));
    rows.push(numeric("eigen-tolerance", labels.eigen_tolerance.as_str(), &spec::EIGEN_TOLERANCE, view.eigen_tolerance));
    rows.push(numeric("eigen-iterations", labels.eigen_iterations.as_str(), &spec::EIGEN_ITERATIONS, view.eigen_max_iterations as f64));
    if let Some(formulation) = &view.formulation {
        rows.push(choice("formulation", labels.formulation.as_str(), "formulation", formulation, vec![("planeStress".into(), labels.plane_stress.as_str().into()), ("planeStrain".into(), labels.plane_strain.as_str().into())], labels.plane_stress.as_str()));
    }
    rows
}
//#endregion 🔖️Render
