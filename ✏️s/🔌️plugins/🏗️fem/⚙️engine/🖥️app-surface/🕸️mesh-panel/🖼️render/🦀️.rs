//! 🖼️ The shared builder of the FEM mesh panel and of the solver rows: every row is a schema-ranged control bound to the command that owns its field, with the range and the default written beside it and a validation error where the stored value leaves the range.
//!
//! 🔗️ Mesh rows bind `setMeshSettings` with `{field}`, the local size list binds `patchMeshSize`, `addMeshSize` and `removeMeshSize`, and the solver rows bind `setAnalysisSettings` with `field` and an optional `windowId`; the host merges a control's own scalar under `value`.

use super::mesh_panel_labels::FemMeshLabels;
use super::mesh_panel_model::{AdaptiveHistoryView, AdaptivePassView, AdaptiveStopView, MeshPanelModel, MeshReportView, MeshSettingsView, MeshSizeView, MeshTargetChoices, MeshTargetKind, SingularityKindView, SolverSettingsView};
use super::mesh_panel_spec::{self as spec, number_text, NumberSpec};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind, Trigger};
use semio_plugin::{retire_unplaced, tree_item_desc, tree_item_with_action, tree_window_indexed_item, ui_node_list, ActionId, BuiltNode, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiMapBuilder, UiText, UiValue, REFERENCE_SELECT_ITEMS_MAX};
use semio_ui_contract as ui;
use semio_ui_contract::{TREE_WINDOW_BODY_NODE_BUDGET, UI_DOCUMENT_NODES};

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
    format!("{} {}. {} {}.", labels.value_range.as_str(), spec.authoring().range_text(), labels.default_value.as_str(), default)
}

fn error_of(context: &MeshPanelContext<'_>, spec: &NumberSpec, value: Option<f64>) -> Option<String> {
    value.filter(|value| !spec.admits(*value)).map(|_| format!("{} {}", context.labels.invalid_value.as_str(), spec.range_text()))
}

fn number_input(context: &MeshPanelContext<'_>, id: &str, spec: &NumberSpec, value: Option<f64>, accessible: &str, action: &str, arguments: UiValue) -> UiAssemblyResult<BuiltNode> {
    let spec = spec.authoring();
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

type SizeControlRow = fn(&str, &str, Option<String>, Option<String>, BuiltNode) -> UiAssemblyResult<BuiltNode>;

fn size_tree_control(id: &str, title: &str, description: Option<String>, error: Option<String>, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let mut row = ui::tree_item(label(title)?).try_id(id).map_err(|_| fault("ui.tree-item.id"))?;
    if let Some(detail) = error.or(description) {
        row = row.description(text(detail)?);
    }
    row.try_child(control).map_err(|_| fault("ui.tree-item.child"))?.try_build().map_err(|_| fault("ui.tree-item"))
}

fn size_number_row(context: &MeshPanelContext<'_>, size: &MeshSizeView, suffix: &str, title: &str, spec: &NumberSpec, value: Option<f64>, row: SizeControlRow) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.{suffix}", context.prefix, size.id);
    let control = number_input(context, &id, spec, value, title, "patchMeshSize", patch_args(&size.id, spec.field)?)?;
    let bounded = spec.min.is_finite() || spec.max.is_finite();
    row(&id, title, bounded.then(|| description_of(context, spec)), error_of(context, spec, value), control)
}

fn coordinate_spec(field: &'static str) -> NumberSpec {
    NumberSpec { field, min: f64::NEG_INFINITY, max: f64::INFINITY, min_open: true, max_open: true, step: 0.1, default: None, whole: false }
}

fn target_id_row(context: &MeshPanelContext<'_>, size: &MeshSizeView, choices: Option<&MeshTargetChoices>, row: SizeControlRow) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.target-id", context.prefix, size.id);
    let title = context.labels.target_id.as_str();
    let options = choices.map_or(&[][..], |choices| choices.options.as_slice());
    let missing = !options.iter().any(|(option, _)| *option == size.target_id);
    if !options.is_empty() && options.len().saturating_add(usize::from(missing)) <= REFERENCE_SELECT_ITEMS_MAX {
        let options = if missing {
            std::borrow::Cow::Owned(std::iter::once((size.target_id.clone(), size.target_id.clone())).chain(options.iter().cloned()).collect())
        } else {
            std::borrow::Cow::Borrowed(options)
        };
        let control = choice_control(context, &id, &size.target_id, &options, title, "patchMeshSize", patch_args(&size.id, "targetId")?)?;
        return row(&id, title, None, None, control);
    }
    let control = ui::input(InputKind::Text).value(text(&size.target_id)?).commit(text("blur")?);
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.input.id"))?, Trigger::Commit, "patchMeshSize", patch_args(&size.id, "targetId")?)?;
    let mut built = control.try_build().map_err(|_| fault("ui.input"))?;
    built.accessibility.label = Some(label(title)?);
    row(&id, title, None, None, built)
}

fn mesh_target_row(context: &MeshPanelContext<'_>, id: &str, title: &str, choices: &MeshTargetChoices, point_dimension: usize, action: &str, arguments: UiValue, row: SizeControlRow) -> UiAssemblyResult<BuiltNode> {
    if !choices.options.is_empty() && choices.options.len() <= REFERENCE_SELECT_ITEMS_MAX {
        let control = choice_control(context, id, "", &choices.options, title, action, arguments)?;
        return row(id, title, None, None, control);
    }
    let control = ui::input(InputKind::Text).value(text("")?).commit(text("blur")?);
    let control = bind(context, control.try_id(format!("{id}.control")).map_err(|_| fault("ui.input.id"))?, Trigger::Commit, action, arguments)?;
    let mut built = control.try_build().map_err(|_| fault("ui.input"))?;
    built.accessibility.label = Some(label(title)?);
    let hint = (choices.kind == MeshTargetKind::Point).then(|| if point_dimension == 3 { "[x, y, z]".into() } else { "[x, y]".into() });
    row(id, title, hint, None, built)
}

fn retarget_size_row(context: &MeshPanelContext<'_>, size: &MeshSizeView, choices: &MeshTargetChoices, point_dimension: usize, row: SizeControlRow) -> UiAssemblyResult<BuiltNode> {
    let kind = choices.kind.key();
    let id = format!("{}.size.{}.target-{kind}", context.prefix, size.id);
    let target = kind_label(context.labels, choices.kind);
    let title = format!("{} · {target}", context.labels.retarget_size.as_str());
    let field = format!("{kind}Target");
    mesh_target_row(context, &id, &title, choices, point_dimension, "patchMeshSize", patch_args(&size.id, &field)?, row)
}

fn remove_button(context: &MeshPanelContext<'_>, size: &MeshSizeView) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.size.{}.remove", context.prefix, size.id);
    let control = ui::button(label(context.labels.remove_size.as_str())?).icon(text("trash")?);
    let control = bind(context, control.try_id(&id).map_err(|_| fault("ui.button.id"))?, Trigger::Activate, "removeMeshSize", args(vec![("id", word(&size.id)?)], None)?)?;
    control.try_build().map_err(|_| fault("ui.button"))
}

enum SizeField<'a> {
    Coordinate(usize),
    TargetId(Option<&'a MeshTargetChoices>),
    Retarget(&'a MeshTargetChoices),
    Size,
    Radius,
    Remove,
}

impl SizeField<'_> {
    fn build(&self, context: &MeshPanelContext<'_>, point_dimension: usize, size: &MeshSizeView, row: SizeControlRow) -> UiAssemblyResult<BuiltNode> {
        let labels = context.labels;
        match self {
            Self::Coordinate(axis) => {
                let (field, title) = [("x", labels.coord_x.as_str()), ("y", labels.coord_y.as_str()), ("z", labels.coord_z.as_str())][*axis];
                size_number_row(context, size, field, title, &coordinate_spec(field), size.at.get(*axis).copied(), row)
            }
            Self::TargetId(choices) => target_id_row(context, size, *choices, row),
            Self::Retarget(choices) => retarget_size_row(context, size, choices, point_dimension, row),
            Self::Size => size_number_row(context, size, "size", labels.size_value.as_str(), &spec::LOCAL_SIZE, Some(size.size), row),
            Self::Radius => size_number_row(context, size, "radius", labels.size_radius.as_str(), &spec::LOCAL_RADIUS, size.radius, row),
            Self::Remove => remove_button(context, size),
        }
    }
}

fn size_fields<'a>(targets: &'a [MeshTargetChoices], point_dimension: usize, size: &MeshSizeView) -> Vec<SizeField<'a>> {
    let mut fields = if size.kind == MeshTargetKind::Point {
        (0..point_dimension).map(SizeField::Coordinate).collect::<Vec<_>>()
    } else {
        vec![SizeField::TargetId(targets.iter().find(|choices| choices.kind == size.kind))]
    };
    fields.extend(targets.iter()
        .filter(|choices| choices.kind != size.kind && (choices.kind == MeshTargetKind::Point || !choices.options.is_empty()))
        .map(SizeField::Retarget));
    fields.extend([SizeField::Size, SizeField::Radius, SizeField::Remove]);
    fields
}

fn size_title(context: &MeshPanelContext<'_>, size: &MeshSizeView) -> String {
    format!("{} ({})", size.id, kind_label(context.labels, size.kind))
}

fn size_section(context: &MeshPanelContext<'_>, model: &MeshPanelModel, size: &MeshSizeView) -> UiAssemblyResult<BuiltNode> {
    let rows = size_fields(&model.targets, model.point_dimension, size).into_iter().map(|field| field.build(context, model.point_dimension, size, field_row)).collect();
    group(&format!("{}.size.{}", context.prefix, size.id), &size_title(context, size), rows)
}

fn size_tree_field(context: &MeshPanelContext<'_>, point_dimension: usize, size: &MeshSizeView, field: &SizeField<'_>) -> UiAssemblyResult<BuiltNode> {
    if matches!(field, SizeField::Remove) {
        let action = (context.mint)("removeMeshSize", args(vec![("id", word(&size.id)?)], None)?)?;
        let key = format!("{}.size.{}.remove", context.prefix, size.id);
        return tree_item_with_action(key, context.labels.remove_size.as_str(), None, action);
    }
    field.build(context, point_dimension, size, size_tree_control)
}

/// 🔍️ The same durable edit controls used by the indexed Mesh panel, for one selected override.
pub fn mesh_size_inspection_rows(context: &MeshPanelContext<'_>, size: &MeshSizeView, targets: &[MeshTargetChoices], point_dimension: usize) -> UiAssemblyResult<ui::UiFixedList<BuiltNode>> {
    ui_node_list(size_fields(targets, point_dimension, size).iter().map(|field| size_tree_field(context, point_dimension, size, field)))
}

fn size_tree(context: &MeshPanelContext<'_>, model: &MeshPanelModel, windows: &TreeWindows<'_>, index_id: &str) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new(format!("{}.sizes.tree", context.prefix))?
        .window_indexed_section(windows, index_id, Some(label(context.labels.mesh_sizes.as_str())?), true, model.sizes.len(), |index| {
            let size = &model.sizes[index];
            let key = format!("{}.size.{}", context.prefix, size.id);
            let branch = ui::tree_item(label(size_title(context, size))?).try_id(&key).map_err(|_| fault("ui.tree-item.id"))?;
            let fields = size_fields(&model.targets, model.point_dimension, size);
            tree_window_indexed_item(windows, branch, &key, false, fields.len(), |index| {
                size_tree_field(context, model.point_dimension, size, &fields[index])
            })
        })?.build()
}

/// 🎯️ Creates an override on the exact selected model entity using the document's current mesh size.
pub fn mesh_size_create_on_entity(context: &MeshPanelContext<'_>, kind: MeshTargetKind, target_id: &str, size: f64) -> UiAssemblyResult<BuiltNode> {
    if kind == MeshTargetKind::Point {
        return Err(fault("fem.mesh.size.point-requires-coordinates"));
    }
    let payload = args(vec![("size", UiValue::Number(size)), ("targetKind", word(kind.key())?), ("targetId", word(target_id)?)], None)?;
    let action = (context.mint)("addMeshSize", payload)?;
    tree_item_with_action(format!("{}.add.{}", context.prefix, kind.key()), add_label(context.labels, kind), None, action)
}

fn add_size_row(context: &MeshPanelContext<'_>, model: &MeshPanelModel, choices: &MeshTargetChoices) -> UiAssemblyResult<BuiltNode> {
    let labels = context.labels;
    let id = format!("{}.add.{}", context.prefix, choices.kind.key());
    let title = add_label(labels, choices.kind);
    if choices.kind != MeshTargetKind::Point && choices.options.is_empty() {
        return text_row(&id, title, labels.no_target.as_str());
    }
    let arguments = args(vec![("size", UiValue::Number(model.default_size)), ("targetKind", word(choices.kind.key())?)], None)?;
    mesh_target_row(context, &id, title, choices, model.point_dimension, "addMeshSize", arguments, field_row)
}

fn size_rows(context: &MeshPanelContext<'_>, model: &MeshPanelModel) -> Vec<UiAssemblyResult<BuiltNode>> {
    let mut rows: Vec<UiAssemblyResult<BuiltNode>> = Vec::new();
    if model.sizes.is_empty() {
        rows.push(text_row(&format!("{}.sizes.empty", context.prefix), context.labels.mesh_sizes.as_str(), context.labels.no_sizes.as_str()));
    }
    rows.extend(model.sizes.iter().map(|size| size_section(context, model, size)));
    rows.extend(model.targets.iter().map(|choices| add_size_row(context, model, choices)));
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

enum ReportField {
    Truncated,
    Elements,
    Nodes,
    MinAngle,
    MaxAngle,
    MaxAspect,
    Edges,
    ErrorEstimate(f64),
    Histogram(usize, u32),
    NoSingularities,
    Singularity(usize),
}

const QUALITY_METRICS: [ReportField; 6] = [
    ReportField::Elements,
    ReportField::Nodes,
    ReportField::MinAngle,
    ReportField::MaxAngle,
    ReportField::MaxAspect,
    ReportField::Edges,
];

fn report_fields(report: &MeshReportView) -> impl Iterator<Item = ReportField> + '_ {
    report.truncated.then_some(ReportField::Truncated).into_iter()
        .chain(QUALITY_METRICS)
        .chain(report.error_estimate.map(ReportField::ErrorEstimate))
        .chain(report.angle_histogram.iter().copied().enumerate().filter(|(_, count)| *count > 0).map(|(index, count)| ReportField::Histogram(index, count)))
        .chain(report.singularities.is_empty().then_some(ReportField::NoSingularities))
        .chain((0..report.singularities.len()).map(ReportField::Singularity))
}

impl ReportField {
    fn build(self, context: &MeshPanelContext<'_>, report: &MeshReportView, base: &str, windowed: bool) -> UiAssemblyResult<BuiltNode> {
        let labels = context.labels;
        let (suffix, title, value) = match self {
            Self::Truncated => ("truncated".into(), labels.mesh_quality.as_str().to_owned(), labels.truncated_warning.as_str().to_owned()),
            Self::Elements => ("elements".into(), labels.quality_elements.as_str().to_owned(), report.elements.to_string()),
            Self::Nodes => ("nodes".into(), labels.quality_nodes.as_str().to_owned(), report.nodes.to_string()),
            Self::MinAngle => ("min-angle".into(), labels.smallest_angle.as_str().to_owned(), format!("{}°", number_cell(report.min_angle_deg))),
            Self::MaxAngle => ("max-angle".into(), labels.largest_angle.as_str().to_owned(), format!("{}°", number_cell(report.max_angle_deg))),
            Self::MaxAspect => ("max-aspect".into(), labels.max_aspect.as_str().to_owned(), number_cell(report.max_aspect_ratio)),
            Self::Edges => ("edges".into(), labels.edge_range.as_str().to_owned(), format!("{} – {}", number_cell(report.min_edge), number_cell(report.max_edge))),
            Self::ErrorEstimate(error) => ("error-estimate".into(), labels.error_estimate.as_str().to_owned(), format!("{} %", number_cell(error))),
            Self::Histogram(bucket, count) => {
                let (low, high) = (bucket as f64 * report.bucket_deg, (bucket + 1) as f64 * report.bucket_deg);
                (format!("histogram.{bucket}"), format!("{} {}–{}°", labels.angle_histogram.as_str(), number_cell(low), number_cell(high)), count.to_string())
            }
            Self::NoSingularities => ("singularities".into(), labels.singularity_list.as_str().to_owned(), labels.no_singularities.as_str().to_owned()),
            Self::Singularity(index) => {
                let singularity = &report.singularities[index];
                let value = format!("({}, {})  {} {}", number_cell(singularity.at[0]), number_cell(singularity.at[1]), labels.size_value.as_str(), number_cell(singularity.size));
                (format!("singularity.{index}"), singularity_title(labels, singularity.kind), value)
            }
        };
        let id = format!("{base}.{suffix}");
        if windowed {
            return tree_item_desc(id, title, Some(value));
        }
        if matches!(self, Self::Truncated) {
            return warning_row(&id, &title, &value);
        }
        text_row(&id, &title, &value)
    }
}

fn report_title(context: &MeshPanelContext<'_>, report: &MeshReportView) -> String {
    format!("{} {}", context.labels.report_of.as_str(), report.owner_id)
}

fn report_section(context: &MeshPanelContext<'_>, report: &MeshReportView) -> UiAssemblyResult<BuiltNode> {
    let base = format!("{}.report.{}", context.prefix, report.owner_id);
    let rows = report_fields(report).map(|field| field.build(context, report, &base, false)).collect();
    group(&base, &report_title(context, report), rows)
}

fn quality_tree(context: &MeshPanelContext<'_>, model: &MeshPanelModel, windows: &TreeWindows<'_>, key: &str) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new(format!("{}.report.tree", context.prefix))?
        .window_indexed_section(windows, key, Some(label(context.labels.mesh_quality.as_str())?), true, model.reports.len(), |index| {
            let report = &model.reports[index];
            let base = format!("{}.report.{}", context.prefix, report.owner_id);
            let branch = ui::tree_item(label(report_title(context, report))?).try_id(&base).map_err(|_| fault("ui.tree-item.id"))?;
            tree_window_indexed_item(windows, branch, &base, false, report_row_count(report), |index| {
                let field = report_fields(report).nth(index).ok_or_else(|| fault("fem.mesh.report.field"))?;
                field.build(context, report, &base, true)
            })
        })?.build()
}

const ROW_NODES: usize = 2;
const WRAPPER_NODES: usize = 4;

fn report_row_count(report: &MeshReportView) -> usize {
    let histogram = report.angle_histogram.iter().filter(|count| **count > 0).count();
    usize::from(report.truncated) + QUALITY_METRICS.len() + usize::from(report.error_estimate.is_some()) + histogram + report.singularities.len().max(1)
}

fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 📏️ Charges whole inline reports, after fixed and viewport nodes have been reserved.
pub(crate) fn reports_fit(fixed: usize, reports: &[MeshReportView]) -> bool {
    let Some(remaining) = UI_DOCUMENT_NODES.checked_sub(fixed) else { return false; };
    reports.iter().try_fold(remaining, |remaining, report| {
        remaining.checked_sub(2 + ROW_NODES * report_row_count(report))
    }).is_some()
}

/// 🪜️ The error history of the adaptive loop: the target, one row per finished pass (elements and error) and why the loop ended (or that it still runs).
fn adaptive_pass_text(context: &MeshPanelContext<'_>, history: &AdaptiveHistoryView, pass: &AdaptivePassView) -> (String, String) {
    let labels = context.labels;
    (
        format!("{} {}/{}", labels.adaptive_pass.as_str(), pass.iteration, history.iteration_limit),
        format!("{} {}: {} %", pass.elements, labels.adaptive_pass_value.as_str(), number_cell((pass.error_percent * 100.0).round() / 100.0)),
    )
}

fn adaptive_history_tree(context: &MeshPanelContext<'_>, history: &AdaptiveHistoryView, windows: &TreeWindows<'_>, key: &str) -> UiAssemblyResult<BuiltNode> {
    let base = format!("{}.adaptive-history", context.prefix);
    PanelTreeBuilder::new(format!("{base}.tree"))?
        .window_indexed_section(windows, key, Some(label(context.labels.adaptive_pass.as_str())?), true, history.passes.len(), |index| {
            let pass = &history.passes[index];
            let (title, value) = adaptive_pass_text(context, history, pass);
            tree_item_desc(format!("{base}.pass.{}", pass.iteration), title, Some(value))
        })?.build()
}

fn adaptive_history_section(context: &MeshPanelContext<'_>, history: &AdaptiveHistoryView, inline_passes: bool) -> UiAssemblyResult<BuiltNode> {
    let (labels, base) = (context.labels, format!("{}.adaptive-history", context.prefix));
    let mut rows = vec![text_row(&format!("{base}.target"), labels.adaptive_target.as_str(), &format!("{} %", number_cell(history.target_percent)))];
    if inline_passes {
        rows.extend(history.passes.iter().map(|pass| {
            let (title, value) = adaptive_pass_text(context, history, pass);
            text_row(&format!("{base}.pass.{}", pass.iteration), &title, &value)
        }));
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
const COMPACT_OVERRIDES: usize = 4;
const COMPACT_ADAPTIVE_PASSES: usize = 8;
const EDIT_WINDOW_NODES: usize = 24;
const HISTORY_WINDOW_NODES: usize = 12;
const QUALITY_WINDOW_NODES: usize = 12;

fn with_chrome_items<T>(windows: &TreeWindows<'_>, chrome: &[&BuiltNode], render: impl FnOnce() -> UiAssemblyResult<T>) -> UiAssemblyResult<T> {
    match chrome.split_first() {
        Some((node, rest)) => windows.with_sibling_row_reserve(node, || with_chrome_items(windows, rest, render)),
        None => render(),
    }
}

/// 🕸️ Renders the settings and an indexed edit tree when local overrides outgrow the compact panel.
pub fn render_mesh_panel(context: &MeshPanelContext<'_>, model: &MeshPanelModel, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let labels = context.labels;
    let prefix = context.prefix;
    let mut sections = vec![
        section(&format!("{prefix}.settings"), labels.mesh_settings.as_str(), settings_rows(context, model))?,
        section(&format!("{prefix}.singularities"), labels.mesh_singularities.as_str(), singularity_rows(context, &model.settings))?,
        section(&format!("{prefix}.adaptive"), labels.mesh_adaptive.as_str(), adaptive_rows(context, &model.settings))?,
    ];
    let windowed_history = model.adaptive.as_ref().filter(|history| history.passes.len() > COMPACT_ADAPTIVE_PASSES);
    let history = model.adaptive.as_ref().map(|history| adaptive_history_section(context, history, windowed_history.is_none())).transpose()?;
    let history_room = if windowed_history.is_some() { HISTORY_WINDOW_NODES } else { 0 };
    let fixed = WRAPPER_NODES + 2 + sections.iter().map(node_count).sum::<usize>() + history.iter().map(node_count).sum::<usize>();
    let sizes_id = format!("{prefix}.sizes");
    let compact = if model.sizes.len() <= COMPACT_OVERRIDES {
        let compact = section(&sizes_id, labels.mesh_sizes.as_str(), size_rows(context, model))?;
        let occupied = fixed + node_count(&compact) + history_room;
        let quality_room = if !model.reports.is_empty() && !reports_fit(occupied, &model.reports) { QUALITY_WINDOW_NODES } else { 0 };
        if occupied + quality_room <= UI_DOCUMENT_NODES {
            Some(compact)
        } else {
            retire_unplaced(compact);
            None
        }
    } else {
        None
    };
    let (windowed_sizes, sizes) = match compact {
        Some(compact) => (false, compact),
        None => {
            let rows = model.targets.iter().map(|choices| add_size_row(context, model, choices)).collect();
            (true, section(&sizes_id, labels.mesh_sizes.as_str(), rows)?)
        }
    };
    let report_budget = fixed + node_count(&sizes) + history_room + if windowed_sizes { EDIT_WINDOW_NODES } else { 0 };
    sections.push(sizes);
    let windowed_quality = !model.reports.is_empty() && !reports_fit(report_budget, &model.reports);
    let mut quality_rows = match (model.reports.is_empty(), windowed_quality) {
        (true, _) if report_budget + ROW_NODES <= UI_DOCUMENT_NODES => {
            vec![text_row(&format!("{prefix}.report.empty"), labels.mesh_quality.as_str(), labels.no_report.as_str())]
        }
        (false, false) => model.reports.iter().map(|report| report_section(context, report)).collect(),
        _ => Vec::new(),
    };
    quality_rows.extend(history.into_iter().map(Ok));
    let quality = section(&format!("{prefix}.quality"), labels.mesh_quality.as_str(), quality_rows)?;
    let viewports = usize::from(windowed_sizes) + usize::from(windowed_history.is_some()) + usize::from(windowed_quality);
    let (size_tree, history_tree, quality_tree) = if viewports > 0 {
        let size_key = format!("{sizes_id}.index");
        let history_key = format!("{prefix}.adaptive-history.index");
        let quality_key = format!("{prefix}.report.index");
        let chrome = WRAPPER_NODES + 1 + viewports + sections.iter().map(node_count).sum::<usize>() + node_count(&quality);
        let headroom = UI_DOCUMENT_NODES - TREE_WINDOW_BODY_NODE_BUDGET;
        let key = if windowed_sizes { &size_key } else if windowed_history.is_some() { &history_key } else { &quality_key };
        if !windows.try_debit_row_chrome(key, chrome.saturating_sub(headroom)) {
            return Err(fault("fem.mesh.window.chrome"));
        }
        let fixed: Vec<_> = sections.iter().chain(std::iter::once(&quality)).collect();
        with_chrome_items(windows, &fixed, || {
            let sizes = windowed_sizes.then(|| size_tree(context, model, windows, &size_key)).transpose()?;
            let history = windowed_history.map(|history| adaptive_history_tree(context, history, windows, &history_key)).transpose()?;
            let quality = windowed_quality.then(|| quality_tree(context, model, windows, &quality_key)).transpose()?;
            Ok((sizes, history, quality))
        })?
    } else {
        (None, None, None)
    };
    sections.extend(size_tree);
    sections.push(quality);
    sections.extend(quality_tree);
    sections.extend(history_tree);
    ui::column()
        .try_id(prefix)
        .map_err(|_| fault("ui.column.id"))?
        .try_children(ui_node_list(sections.into_iter().map(Ok))?)
        .map_err(|_| fault("ui.column.children"))?
        .try_build()
        .map_err(|_| fault("ui.column"))
}

/// 🧱️ The container used to present a solver control.
#[derive(Clone, Copy)]
pub enum SolverRowLayout {
    Field,
    TreeItem,
}

impl SolverRowLayout {
    fn build(self, id: &str, title: &str, description: String, error: Option<String>, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
        match self {
            Self::Field => field_row(id, title, Some(description), error, control),
            Self::TreeItem => ui::tree_item(label(title)?)
                .description(text(error.unwrap_or(description))?)
                .try_id(id)
                .map_err(|_| fault("ui.tree-item.id"))?
                .try_child(control)
                .map_err(|_| fault("ui.tree-item.child"))?
                .try_build()
                .map_err(|_| fault("ui.tree-item")),
        }
    }
}

/// 🧮️ Document solver controls for the Results or Inspection panel. Iteration controls appear when the iterative solver is selected.
pub fn solver_rows(context: &MeshPanelContext<'_>, view: &SolverSettingsView, layout: SolverRowLayout) -> Vec<UiAssemblyResult<BuiltNode>> {
    let labels = context.labels;
    let prefix = context.prefix;
    let numeric = |suffix: &str, title: &str, spec: &NumberSpec, value: f64| -> UiAssemblyResult<BuiltNode> {
        let id = format!("{prefix}.{suffix}");
        let control = number_input(context, &id, spec, Some(value), title, "setAnalysisSettings", args(vec![("field", word(spec.field)?)], context.window_id)?)?;
        layout.build(&id, title, description_of(context, spec), error_of(context, spec, Some(value)), control)
    };
    let choice = |suffix: &str, title: &str, field: &str, value: &str, options: Vec<(String, String)>, default: &str| -> UiAssemblyResult<BuiltNode> {
        let id = format!("{prefix}.{suffix}");
        let control = choice_control(context, &id, value, &options, title, "setAnalysisSettings", args(vec![("field", word(field)?)], context.window_id)?)?;
        layout.build(&id, title, format!("{} {}.", labels.default_value.as_str(), default), None, control)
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
