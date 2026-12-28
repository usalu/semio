//! 🧭️ Shared worksheet navigation and layout for spreadsheet views.

use super::lifecycle::{default_name, lifecycle_labels, plan, RowPlan, SheetLifecycleLabels, ADD_COMMAND, MOVE_COMMAND, REMOVE_COMMAND, RENAME_COMMAND};
use super::SHEETS_DOMAIN;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::column_letter};
use semio_plugin::app::{PanelTreeBuilder, TableWindowKit, TreeWindowKit, WindowKit};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::{HasBase, HasChildren};
use semio_plugin::{Buildable, BuiltNode, PluginAssemblyError, TreeWindows, UiText, WindowKindDefinition};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeMap;

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
pub const NAVIGATOR_KIND_ID: &str = TreeWindowKit::KIND_ID;
pub const NAVIGATOR_BODY_KEY: &str = TreeWindowKit::KIND_ID;
pub const SHEET_GRANULARITY: &str = "worksheet";
const ADD_ROW_ID: &str = "xlsx-sheets-add";
const ADD_ROW_BUTTON_ID: &str = "xlsx-sheets-add-button";

/// ✏️ Names an editable grid by its workbook relationship.
pub fn editor_grid_key(relationship_id: &str) -> String {
    grid_key("xlsx-sheet-", relationship_id)
}

/// 👁️ Names a read-only grid by its workbook relationship.
pub fn viewer_grid_key(relationship_id: &str) -> String {
    grid_key("xlsx-viewer-sheet-", relationship_id)
}

/// 🔗 Labels a covered cell with the address of the merged cell's anchor.
pub fn covered_cell_label(label: &str, (row, column): (u32, u32), locale: Locale) -> String {
    let anchor = format!("{}{row}", column_letter(column));
    match locale {
        Locale::En => format!("{label} merged with {anchor}"),
        Locale::De => format!("{label} verbunden mit {anchor}"),
    }
}

fn grid_key(prefix: &str, relationship_id: &str) -> String {
    let separator = semio_plugin::TREE_WINDOW_PATH_SEPARATOR;
    if relationship_id.contains('%') || relationship_id.contains(separator) {
        let escaped = relationship_id.replace('%', "%25").replace(separator, "%E2%90%9F");
        format!("{prefix}{escaped}-grid")
    } else {
        format!("{prefix}{relationship_id}-grid")
    }
}

pub fn navigator_definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Worksheets", "Arbeitsblätter"), icon_id: "list-tree".into(), ..TreeWindowKit::window_kind() }
}

pub fn layout(details_kinds: &[&str]) -> semio_plugin::WindowLayout {
    use semio_plugin::{Axis, WindowLayout, WindowLayoutNode};
    let window = |kind: &str| WindowLayoutNode::Window { window_kind_id: kind.into(), title: None, instance_id: None, template_id: None, corner: None };
    let stack = |size, kinds: &[&str]| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: kinds.iter().map(|kind| window(kind)).collect() };
    let mut children = vec![stack(0.20, &[NAVIGATOR_KIND_ID]), stack(if details_kinds.is_empty() { 0.80 } else { 0.55 }, &[WINDOW_KIND_ID])];
    if !details_kinds.is_empty() { children.push(stack(0.25, details_kinds)); }
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children } }
}

pub fn render_navigator(document: &XlsxSnapshot, windows: &TreeWindows<'_>, controller_id: &'static str, sheets_label: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_sheets(document, windows, controller_id, sheets_label, None, false)
}

/// 👁️ Renders only visible worksheet rows for the read-only viewer.
pub fn render_viewer_navigator(document: &XlsxSnapshot, windows: &TreeWindows<'_>, controller_id: &'static str, sheets_label: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_sheets(document, windows, controller_id, sheets_label, None, true)
}

/// ✏️ Editor worksheet navigator: every row also renames inline, moves up or down and removes, and a final row adds a worksheet. Each control pre-fills the arguments of the matching app command, so the command palette path stays the same command.
pub fn render_editor_navigator(
    document: &XlsxSnapshot,
    windows: &TreeWindows<'_>,
    controller_id: &'static str,
    sheets_label: &str,
    locale: Locale,
    publication_revision: Option<semio_plugin::UiPublicationRevision>,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_sheets(document, windows, controller_id, sheets_label, Some(Lifecycle { controller_id, labels: lifecycle_labels(locale), publication_revision }), false)
}

struct Lifecycle {
    controller_id: &'static str,
    labels: &'static SheetLifecycleLabels,
    publication_revision: Option<semio_plugin::UiPublicationRevision>,
}

enum Entry<'a> {
    Sheet(&'a RowPlan),
    Add,
}

fn render_sheets(document: &XlsxSnapshot, windows: &TreeWindows<'_>, controller_id: &'static str, sheets_label: &str, lifecycle: Option<Lifecycle>, visible_only: bool) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let worksheets = if visible_only { super::viewer_worksheets(document)? } else { semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))? };
    let plans = plan(&worksheets);
    let entries: Vec<Entry<'_>> = plans.iter().map(Entry::Sheet).chain(lifecycle.as_ref().map(|_| Entry::Add)).collect();
    PanelTreeBuilder::new("xlsx-sheets")?
        .window_section(windows, "xlsx-sheets", Some(ui::Label(UiText::clipped(sheets_label))), true, &entries, |entry| match (entry, lifecycle.as_ref()) {
            (Entry::Add, Some(lifecycle)) => add_row(&worksheets, windows, lifecycle),
            (Entry::Add, None) => Err(PluginAssemblyError::new("xlsx.sheet-item", "the add row needs lifecycle controls")),
            (Entry::Sheet(row), lifecycle) => sheet_row(row, windows, lifecycle),
        })?
        .interaction_domain(controller_id, SHEETS_DOMAIN)?.build()
}

fn row_error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "worksheet row exceeds the UI bound")
}

fn arena_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("worksheet lifecycle {stage} admission failed: the UiValue arena has no free credit"))
}

fn arguments(entries: impl IntoIterator<Item = (&'static str, ui::UiValue)>) -> semio_plugin::UiAssemblyResult<ui::UiValue> {
    let mut map = ui::UiMapBuilder::try_new().ok_or_else(|| arena_error("argument map"))?;
    for (key, value) in entries {
        map.try_insert(key.to_string(), value).map_err(|_| arena_error("argument entry"))?;
    }
    Ok(ui::UiValue::Map(map.finish()))
}

fn text_argument(key: &'static str, value: &str) -> semio_plugin::UiAssemblyResult<(&'static str, ui::UiValue)> {
    Ok((key, ui::UiValue::Text(UiText::try_from_str(value).ok_or_else(|| row_error("xlsx.sheet-argument"))?)))
}

fn command_action(controller_id: &str, command: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::ActionId> {
    semio_plugin::ActionId::try_v1(controller_id, command).ok_or_else(|| row_error("xlsx.sheet-action"))
}

fn command_button(id: &str, title: &str, icon: &str, controller_id: &str, command: &str, args: ui::UiValue, disabled_because: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut builder = ui::button(ui::Label(UiText::clipped(title))).icon(UiText::clipped(icon)).try_id(id).map_err(|_| row_error("xlsx.sheet-control"))?;
    if let Some(reason) = disabled_because {
        builder = builder.disabled(true).try_describe(reason).map_err(|_| row_error("xlsx.sheet-control"))?;
    }
    builder.try_on_with(ui::Trigger::Activate, command_action(controller_id, command)?, args).map_err(|_| row_error("xlsx.sheet-control"))?.try_build().map_err(|_| row_error("xlsx.sheet-control"))
}

fn rename_input(row: &RowPlan, lifecycle: &Lifecycle) -> semio_plugin::UiAssemblyResult<Option<BuiltNode>> {
    let controller_id = lifecycle.controller_id;
    let (Some(value), Some(draft_target)) = (
        UiText::try_from_str(&row.name),
        UiText::try_from_str(&format!("stdio-input.v1/{}/{}/{}/{}/{}/{}", controller_id.len(), controller_id, RENAME_COMMAND.len(), RENAME_COMMAND, row.id.len(), row.id)),
    ) else { return Ok(None) };
    let mut builder = ui::input(ui::InputKind::Text).value(value).commit(UiText::clipped("blur")).draft_target(draft_target)
        .try_label(lifecycle.labels.rename.as_str()).map_err(|_| row_error("xlsx.sheet-control"))?
        .try_id(format!("{}-rename", row.id)).map_err(|_| row_error("xlsx.sheet-control"))?;
    if let Some(revision) = lifecycle.publication_revision {
        builder = builder.publication_revision(revision);
    }
    let args = arguments([text_argument("name", &row.name)?])?;
    builder.try_on_with(ui::Trigger::Commit, command_action(controller_id, RENAME_COMMAND)?, args).map_err(|_| row_error("xlsx.sheet-control"))?.try_build().map(Some).map_err(|_| row_error("xlsx.sheet-control"))
}

fn control_group(id: String, controls: Vec<BuiltNode>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut builder = ui::row().try_id(id).map_err(|_| row_error("xlsx.sheet-controls"))?;
    for control in controls {
        builder = builder.try_child(control).map_err(|_| row_error("xlsx.sheet-controls"))?;
    }
    builder.try_build().map_err(|_| row_error("xlsx.sheet-controls"))
}

fn charge(windows: &TreeWindows<'_>, row_id: &str, node: &BuiltNode) -> semio_plugin::UiAssemblyResult<()> {
    let (mut records, mut frontier) = (0usize, vec![node]);
    while let Some(next) = frontier.pop() {
        records += 1;
        frontier.extend(next.children.iter());
    }
    if windows.try_debit_row_chrome(row_id, records) { Ok(()) } else { Err(PluginAssemblyError::new("ui.fixed-capacity", "worksheet row controls exceed the body node ledger")) }
}

fn sheet_controls(row: &RowPlan, lifecycle: &Lifecycle) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let (controller_id, labels) = (lifecycle.controller_id, lifecycle.labels);
    let mut controls = Vec::new();
    controls.extend(rename_input(row, lifecycle)?);
    for (suffix, title, icon, destination) in [("up", labels.move_up.as_str(), "arrow-up", row.move_up), ("down", labels.move_down.as_str(), "arrow-down", row.move_down)] {
        if let Some(position) = destination {
            let args = arguments([text_argument("name", &row.name)?, ("position", ui::UiValue::Number(f64::from(position)))])?;
            controls.push(command_button(&format!("{}-{suffix}", row.id), title, icon, controller_id, MOVE_COMMAND, args, None)?);
        }
    }
    let reason = (!row.remove).then(|| labels.remove_last.as_str());
    controls.push(command_button(&format!("{}-remove", row.id), labels.remove.as_str(), "trash-2", controller_id, REMOVE_COMMAND, arguments([text_argument("name", &row.name)?])?, reason)?);
    control_group(format!("{}-controls", row.id), controls)
}

fn sheet_row(row: &RowPlan, windows: &TreeWindows<'_>, lifecycle: Option<&Lifecycle>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut item = ui::tree_item_builder(ui::Label(UiText::clipped(&row.name)))
        .try_id(&row.id).map_err(|_| PluginAssemblyError::new("xlsx.sheet-item", "worksheet name exceeds the UI bound"))?
        .granularity(UiText::clipped(SHEET_GRANULARITY)).default_open(lifecycle.is_some());
    if let Some(lifecycle) = lifecycle {
        let controls = sheet_controls(row, lifecycle)?;
        charge(windows, &row.id, &controls)?;
        item = item.try_child(controls).map_err(|_| row_error("xlsx.sheet-item"))?;
    }
    item.try_build().map_err(|_| row_error("xlsx.sheet-item"))
}

fn add_row(worksheets: &[(String, String)], windows: &TreeWindows<'_>, lifecycle: &Lifecycle) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let labels = lifecycle.labels;
    let name = default_name(worksheets, labels.default_name.as_str());
    let args = arguments([text_argument("name", &name)?])?;
    let button = ui::button(ui::Label(UiText::clipped(&name))).icon(UiText::clipped("plus")).try_id(ADD_ROW_BUTTON_ID).map_err(|_| row_error("xlsx.sheet-control"))?
        .try_label(format!("{} {name}", labels.add.as_str())).map_err(|_| row_error("xlsx.sheet-control"))?
        .try_on_with(ui::Trigger::Activate, command_action(lifecycle.controller_id, ADD_COMMAND)?, args).map_err(|_| row_error("xlsx.sheet-control"))?
        .try_build().map_err(|_| row_error("xlsx.sheet-control"))?;
    let controls = control_group(format!("{ADD_ROW_ID}-controls"), vec![button])?;
    charge(windows, ADD_ROW_ID, &controls)?;
    ui::tree_item_builder(ui::Label(UiText::clipped(labels.add.as_str()))).try_id(ADD_ROW_ID).map_err(|_| row_error("xlsx.sheet-item"))?
        .default_open(true).try_child(controls).map_err(|_| row_error("xlsx.sheet-item"))?
        .try_build().map_err(|_| row_error("xlsx.sheet-item"))
}

/// 🛠️ The ambient app Tool that owns the worksheet pick: the navigator's single selection is app-wide sheet focus that every grid without a pin follows.
pub const WORKSHEET_TOOL_ID: &str = "selectWorksheet";

/// 🗂️ The always-on, toolbar-less Tool of sheet focus.
pub fn worksheet_tool() -> semio_plugin::ToolDefinition {
    semio_plugin::ToolDefinition { id: WORKSHEET_TOOL_ID.into(), label: LocalizedLabel::native("Select worksheet", "Arbeitsblatt auswählen"), icon_id: "table".into(), keys: None, run: None }
}

/// 🗂️ Binds the single active worksheet, owned by the ambient `selectWorksheet` Tool, to the navigator and its dependent grid. `broadcast: false` keeps each peer's sheet focus private; it does not limit which windows follow it.
pub fn install_sheet_interaction(definition: &mut semio_plugin::AppDefinition, grid_kind: &str, navigator_kind: &str) {
    definition.interactions.push(semio_plugin::InteractionDefinition {
        id: SHEETS_DOMAIN.into(),
        label: LocalizedLabel::native("Worksheets", "Arbeitsblätter"),
        granularities: vec![semio_plugin::GranularityDefinition { id: SHEET_GRANULARITY.into(), label: LocalizedLabel::native("Worksheet", "Arbeitsblatt"), icon_id: "table".into() }],
        hierarchy: semio_plugin::HierarchyProvider::Topology,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick],
            merges: vec![semio_plugin::MergeMode::Replace],
            transitive: false,
            broadcast: false,
        },
    });
    definition.scopes.ambient_tools.push(worksheet_tool());
    definition.scopes.interaction_owners.push(semio_plugin::InteractionOwnerDefinition { interaction_id: SHEETS_DOMAIN.into(), owner: semio_plugin::InteractionOwner::Tool(WORKSHEET_TOOL_ID.into()) });
    for window in definition.window_kinds.iter_mut().filter(|window| window.id == grid_kind || window.id == navigator_kind) {
        window.interactions.push(semio_plugin::InteractionRef::new(SHEETS_DOMAIN));
    }
    for action in semio_plugin::interaction_action_definitions(definition) {
        if !definition.actions.iter().any(|declared| declared.id == action.id) {
            definition.actions.push(action);
        }
    }
}

/// 🗺️ Enumerates worksheet relationship identities in workbook order.
pub fn sheet_topology(index: &[(String, String)]) -> semio_plugin::InteractionTopology {
    let ordered = index.iter().map(|(id, _)| semio_plugin::TopologyNode { id: id.clone(), granularity: SHEET_GRANULARITY.into(), parent: None }).collect();
    semio_plugin::InteractionTopology { domains: BTreeMap::from([(SHEETS_DOMAIN.into(), semio_plugin::DomainTopology { ordered })]) }
}
