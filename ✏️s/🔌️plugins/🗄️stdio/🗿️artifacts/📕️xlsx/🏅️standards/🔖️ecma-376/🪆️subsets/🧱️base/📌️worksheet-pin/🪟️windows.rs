//! 🧭️ Shared worksheet navigation and layout for spreadsheet views.

use super::SHEETS_DOMAIN;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_plugin::app::{PanelTreeBuilder, TableWindowKit, TreeWindowKit, WindowKit};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::{Buildable, BuiltNode, PluginAssemblyError, TreeWindows, UiText, WindowKindDefinition};
use semio_ui_locale::LocalizedLabel;
use std::collections::BTreeMap;

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
pub const NAVIGATOR_KIND_ID: &str = TreeWindowKit::KIND_ID;
pub const NAVIGATOR_BODY_KEY: &str = TreeWindowKit::KIND_ID;
pub const SHEET_GRANULARITY: &str = "worksheet";

pub fn navigator_definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Worksheets", "Arbeitsblätter"), icon_id: "list-tree".into(), ..TreeWindowKit::window_kind() }
}

pub fn layout(details_kind: Option<&str>) -> semio_plugin::WindowLayout {
    use semio_plugin::{Axis, WindowLayout, WindowLayoutNode};
    let stack = |size, kind: &str| WindowLayoutNode::Stack { size: Some(size), active_window_id: None, children: vec![WindowLayoutNode::Window { window_kind_id: kind.into(), title: None, instance_id: None, template_id: None, corner: None }] };
    let mut children = vec![stack(0.20, NAVIGATOR_KIND_ID), stack(if details_kind.is_some() { 0.55 } else { 0.80 }, WINDOW_KIND_ID)];
    if let Some(kind) = details_kind { children.push(stack(0.25, kind)); }
    WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children } }
}

pub fn render_navigator(document: &XlsxSnapshot, windows: &TreeWindows<'_>, controller_id: &'static str, sheets_label: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let worksheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    PanelTreeBuilder::new("xlsx-sheets")?
        .window_section(windows, "xlsx-sheets", Some(ui::Label(UiText::clipped(sheets_label))), true, &worksheets, |(id, name)| {
            ui::tree_item_builder(ui::Label(UiText::clipped(name)))
                .try_id(id).map_err(|_| PluginAssemblyError::new("xlsx.sheet-item", "worksheet name exceeds the UI bound"))?
                .granularity(UiText::clipped(SHEET_GRANULARITY)).default_open(false).try_build()
                .map_err(|_| PluginAssemblyError::new("xlsx.sheet-item", "worksheet row exceeds the UI bound"))
        })?
        .interaction_domain(controller_id, SHEETS_DOMAIN)?.build()
}

/// 🗂️ Binds the single active worksheet to the navigator and its dependent grid.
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
