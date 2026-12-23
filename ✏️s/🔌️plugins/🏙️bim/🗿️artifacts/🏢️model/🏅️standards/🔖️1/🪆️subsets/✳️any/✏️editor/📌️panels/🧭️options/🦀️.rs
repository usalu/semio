//! 🧭️ Accessible workset management and per-window option switcher; authored changes reuse entity commands.
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{bim_action, tree_item_with_icon, ui_label, ui_value_map, ui_value_text, ui_capacity_error};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_plugin::{BuiltNode, PanelTreeBuilder, PanelTabDefinition, PanelTabKind, PanelGroup, TreeWindows, UiAssemblyResult, Buildable, HasChildren};
use semio_ui_locale::Label;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{OptionSelection, WorksetVisibility, selected_option, workset_visibility};
pub const BODY_KEY: &str = "bim.edit.options";
/// 🪪️ The unique id of this panel tab, a child of the framework inspection tab.
pub const PANEL_TAB_ID: &str = "bim.panel.options";
/// 🧱️ One shared management panel, registered with the artifact editor.
pub fn definition() -> PanelTabDefinition { PanelTabDefinition { kind: PanelTabKind::App(PANEL_TAB_ID.into()), label: BimLabels::localized(|labels| labels.panel_options), group: PanelGroup::Details, body_key: Some(BODY_KEY.into()), children: Vec::new() } }
fn create(kind: &str, parent: &str, name: &str) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_icon(format!("bim.options.create.{kind}.{parent}"), Label::data(name), "plus", bim_action("createEntity", Some(ui_value_map([("kind", ui_value_text(kind)?), ("parent", ui_value_text(parent)?), ("name", ui_value_text(name)?)])?)))
}
fn entity(snapshot: &ModelSnapshot, kind: &str, id: &str, description: &str) -> UiAssemblyResult<BuiltNode> {
    let name = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of(kind).and_then(|row| (row.name)(snapshot, id)).unwrap_or_else(|| id.to_owned());
    crate::editor::bim::panels::outliner::leaf(crate::editor::bim::panels::outliner::item(id, &name, "layers", Some(kind), Some(description))?)
}
/// 🧭️ Groups, options and worksets are selectable authored records; properties edits their parameters.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, labels: &BimLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let adds = semio_plugin::ui_node_list([create("option-group", "", labels.kind_option_group.as_str()), create("workset", "", labels.kind_workset.as_str())])?;
    let mut builder = PanelTreeBuilder::new("bim.options")?.section("bim.options.add", Some(ui_label(labels.panel_options.as_str())?), true, adds)?;
    for (id, group) in &snapshot.option_groups {
        let options: Vec<_> = snapshot.design_options.iter().filter(|(_, option)| option.group == *id).collect();
        builder = builder.section(format!("bim.options.group.{id}"), Some(ui_label(&group.name)?), true, semio_plugin::ui_node_list([entity(snapshot, "option-group", id, ""), create("design-option", id, labels.kind_design_option.as_str())])?)?;
        builder = builder.window_section(windows, &format!("bim.options.choices.{id}"), None, false, &options, |(id, option)| entity(snapshot, "design-option", id, if option.primary { labels.field_primary_option.as_str() } else { "" }))?;
    }
    let worksets: Vec<_> = snapshot.worksets.iter().collect();
    builder.window_section(windows, "bim.options.worksets", Some(ui_label(labels.group_worksets.as_str())?), true, &worksets, |(id, _)| entity(snapshot, "workset", id, &inference.option_scope.worksets.get(*id).map_or(0, Vec::len).to_string()))?.build()
}
fn view_row(id: String, label: &str, field: &str, value: &str) -> UiAssemblyResult<BuiltNode> { tree_item_with_icon(id, Label::data(label), "eye", bim_action("setView", Some(ui_value_map([("field", ui_value_text(field)?), ("value", ui_value_text(value)?)])?))) }
/// 🎚️ Choice controls publish only window-local config diffs and wrap the drawing surface.
pub fn with_switcher(snapshot: &ModelSnapshot, inference: &ModelInference, selected: &[OptionSelection], visibility: &[WorksetVisibility], labels: &BimLabels, windows: &TreeWindows<'_>, body: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    if snapshot.option_groups.is_empty() && snapshot.worksets.is_empty() { return Ok(body); }
    fn count(node: &BuiltNode) -> usize { 1 + node.children.iter().map(count).sum::<usize>() }
    if !windows.try_debit_row_chrome("", count(&body)) { return Err(ui_capacity_error()); }
    let mut builder = PanelTreeBuilder::new("bim.options.switcher")?;
    for (group_id, group) in &snapshot.option_groups {
        let current = selected_option(selected, group_id).or_else(|| inference.option_scope.defaults.get(group_id).map(String::as_str)).and_then(|id| snapshot.design_options.get(id)).map(|option| option.name.as_str()).unwrap_or("");
        let heading = format!("{}: {}", group.name, current);
        let options: Vec<_> = snapshot.design_options.iter().filter(|(_, option)| option.group == *group_id).collect();
        builder = builder.window_section(windows, &format!("bim.options.switcher.{group_id}"), Some(ui_label(&heading)?), false, &options, |(id, option)| view_row(format!("bim.options.activate.{id}"), &option.name, &format!("option:{group_id}"), id))?;
    }
    let worksets: Vec<_> = snapshot.worksets.iter().collect();
    builder = builder.window_section(windows, "bim.options.switcher.worksets", Some(ui_label(labels.group_worksets.as_str())?), false, &worksets, |(id, workset)| {
        let shown = workset_visibility(visibility, id).unwrap_or(workset.default_visible);
        view_row(format!("bim.options.visibility.{id}"), &format!("{} · {}", workset.name, if shown { labels.option_hide.as_str() } else { labels.option_visible.as_str() }), &format!("workset:{id}"), if shown { "false" } else { "true" })
    })?;
    semio_ui_contract::column().try_child(builder.build()?).map_err(|_| ui_capacity_error())?.try_child(body).map_err(|_| ui_capacity_error())?.try_build().map_err(|_| ui_capacity_error())
}

#[cfg(test)]
mod scene_budget_tests {
    use super::*;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{DesignOption, OptionGroup};

    fn count(node: &BuiltNode) -> usize { 1 + node.children.iter().map(count).sum::<usize>() }
    fn contains(node: &BuiltNode, key: &str) -> bool { node.key.as_str() == key || node.children.iter().any(|child| contains(child, key)) }

    #[test]
    fn open_options_share_the_scene_page_node_budget() {
        let mut snapshot = ModelSnapshot::default();
        snapshot.option_groups.cold_insert("group".into(), OptionGroup { name: "Options".into() });
        for index in 0..96 {
            snapshot.design_options.cold_insert(format!("option-{index}"), DesignOption { group: "group".into(), name: format!("Option {index}"), primary: false });
        }
        let scene = semio_plugin::World3dScene::base("{}".into(), "x".repeat(1_600_000), "[]".into(), "{}".into());
        let requests = semio_plugin::WindowResourceRequests { window_id: "world", body_key: "body", requests: &[] };
        let body = semio_plugin::scene_surface_with_resources("world", semio_plugin::app::SurfaceKind::World3d, scene, "World", None, &requests).unwrap();
        let mut view = semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native);
        view.tree_windows = vec![semio_plugin::TreeWindowRequest { body_key: "body".into(), node_key: "bim.options.switcher.group".into(), open: Some(true), offset: 0, rows: 96 }];
        let windows = TreeWindows::for_body(&view, "body");
        let wrapped = with_switcher(&snapshot, &ModelInference::default(), &[], &[], &BimLabels::NATIVE_EN, &windows, body).unwrap();
        assert!(count(&wrapped) <= semio_ui_contract::UI_DOCUMENT_NODES);
        assert!(contains(&wrapped, "bim.options.activate.option-0"));
        assert!(windows.nodes_remaining() < semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET);
    }
}
