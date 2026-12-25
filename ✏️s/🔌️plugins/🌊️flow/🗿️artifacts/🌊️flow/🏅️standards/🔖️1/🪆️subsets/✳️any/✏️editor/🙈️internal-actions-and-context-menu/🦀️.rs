//! 🙈️ Internal actions and context menu: the palette-hidden internal action, the context menu items and the content child. See [`super`].

use super::*;
use crate::editor::flow::editor_vocabulary::FLOW_LEVEL_SEPARATOR;
use crate::editor::flow::cluster_ports::port_changes;
use crate::editor::flow::commands::patch_flow_widgets::FUNCTION_MODE_LABELS;
use crate::editor::flow::modes::edit::windows::main::widget_disabled;
use semio_framework_artifact_flow_flow::function_mode;

#[path = "📞️functions/🦀️.rs"]
mod functions;
use functions::{function_rows, hit_function, HitFunction};

//#region 🔖️Constants
/// 🙈️ An action that exists for dispatch but never appears in the command palette.
pub fn flow_internal_action(id: &str, label: LocalizedLabel, kind: ActionKind) -> ActionDefinition {
    ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(id, label, kind) }
}
//#endregion 🔖️Constants

//#region 🔖️ContextMenu
/// 🔁️ The mode of the widget `id` when it runs a body of its own, a cluster or a `call`; `None` for every other widget.
pub fn function_widget_mode<'a>(source: &'a dyn semio_framework_artifact_flow_flow::FlowSnapshotSource, id: &str) -> Option<&'a str> {
    source.widgets().iter().find_map(|widget| match widget {
        Widget::Cluster { id: found, params, .. } if found.as_str() == id => Some(function_mode(params)),
        Widget::Neuron { id: found, neuron_kind, params, .. } if found.as_str() == id && neuron_kind.as_str() == semio_framework_artifact_flow_flow::neural::CALL_KIND => Some(function_mode(params)),
        _ => None,
    })
}

/// 📴️ The row that turns the nodes of `states` (id and whether it is off) off, or all of them on again.
fn disable_item(view_state: &semio_plugin::ViewModel, states: &[(&str, bool)], action: &str, args: impl Fn(&[&str], &str) -> semio_framework_value::DslValue) -> ContextMenuItemSpec {
    let all_off = states.iter().all(|(_, off)| *off);
    let ids: Vec<&str> = states.iter().map(|(id, _)| *id).collect();
    let (english, german) = if all_off { ("Enable", "Aktivieren") } else { ("Disable", "Deaktivieren") };
    ContextMenuItemSpec { id: "toggle-disabled".into(), label: Some(semio_plugin::surface_name(view_state.locale, english, german).into()), checked: Some(all_off), action: Some(action.into()), args: Some(args(&ids, if all_off { "false" } else { "true" })), ..Default::default() }
}

/// 🪜️ The tree of the cluster `path` leads to; `None` for the document's own graph and for a path that names no cluster.
pub fn cluster_tree<'a>(widgets: &'a [Widget], path: &[String]) -> Option<&'a flow::neural::Tree> {
    let (first, rest) = path.split_first()?;
    let top = widgets.iter().find_map(|widget| match widget {
        Widget::Cluster { id, tree, .. } if id == first => Some(tree),
        _ => None,
    })?;
    rest.iter().try_fold(top, |tree, step| tree.neurons.iter().find(|neuron| neuron.id == *step)?.tree.as_deref())
}

/// 🔌️ The rows that add, retype, reorder and remove the inputs and outputs of the cluster `node_id`; renaming takes a name field and lives in the inspector.
fn port_rows<'a>(menu: semio_plugin::Menu<'a>, view_state: &semio_plugin::ViewModel, tree: &flow::neural::Tree, node_id: &str) -> semio_plugin::Menu<'a> {
    menu.group("actions", |group| {
        port_changes(tree).into_iter().filter(|change| !change.typed).fold(group, |group, change| {
            group.item(ContextMenuItemSpec {
                id: format!("cluster-{}-{}", change.field, change.value).replace(':', "-"),
                label: Some(semio_plugin::surface_name(view_state.locale, &change.english, &change.german).into()),
                action: Some("patchFlowWidgets".into()),
                args: Some(semio_plugin::dsl_value!({ "widgetIds": [node_id], "field": change.field.as_str(), "value": change.value.as_str() })),
                ..Default::default()
            })
        })
    })
}

/// 🔁️ The rows of the four run modes of one cluster or `call` node, each dispatching what `args` builds for it.
fn mode_rows<'a>(menu: semio_plugin::Menu<'a>, view_state: &semio_plugin::ViewModel, current: &str, action: &str, args: impl Fn(&str) -> semio_framework_value::DslValue) -> semio_plugin::Menu<'a> {
    menu.group("actions", |group| {
        FUNCTION_MODE_LABELS.iter().fold(group, |group, (mode, english, german)| {
            group.item(ContextMenuItemSpec {
                id: format!("function-mode-{mode}"),
                label: Some(semio_plugin::surface_name(view_state.locale, &format!("Run: {english}"), &format!("Ausführen: {german}")).into()),
                checked: Some(*mode == current),
                action: Some(action.into()),
                args: Some(args(mode)),
                ..Default::default()
            })
        })
    })
}

/// ➕️ The row that opens the canvas search.
fn add_node_item(labels: &FlowPlayLabels) -> ContextMenuItemSpec {
    ContextMenuItemSpec { id: "add-node".into(), label: Some(labels.add_node.into()), icon: Some("plus".into()), action: Some("openSpotlight".into()), ..Default::default() }
}

/// 🖼️ The row that picks another image for one image node.
fn replace_image_item(labels: &FlowPlayLabels, node_id: &str) -> ContextMenuItemSpec {
    ContextMenuItemSpec { id: "replace-image".into(), label: Some(labels.replace_image.into()), icon: Some("image".into()), action: Some("replaceImage".into()), args: Some(semio_plugin::dsl_value!({ "id": node_id })), ..Default::default() }
}

/// 👁️ The row that shows or hides the previews of `ids`.
fn preview_item(labels: &FlowPlayLabels, ids: &[String], all_off: bool) -> ContextMenuItemSpec {
    ContextMenuItemSpec {
        id: "toggle-preview".into(),
        label: Some(if all_off { labels.show_preview.into() } else { labels.hide_preview.into() }),
        icon: Some(if all_off { "eye".into() } else { "eye-off".into() }),
        checked: Some(!all_off),
        action: Some("setPreviewOff".into()),
        args: Some(semio_plugin::dsl_value!({ "ids": ids.to_vec(), "value": !all_off })),
        ..Default::default()
    }
}

/// 🧊️ The rows that choose how the preview draws meshes and how finely it tessellates them.
fn preview_mesh_items(config: &FlowMainWindowConfig, view_state: &semio_plugin::ViewModel) -> Vec<ContextMenuItemSpec> {
    let row = |key: &'static str, value: &'static str, current: &str, en: &'static str, de: &'static str| ContextMenuItemSpec {
        id: format!("preview-{key}-{value}"),
        label: Some(semio_plugin::surface_name(view_state.locale, en, de).into()),
        checked: Some(current == value),
        action: Some("setPreviewMesh".into()),
        args: Some(semio_framework_value::DslValue::object([(key.to_string(), semio_framework_value::DslValue::String(value.to_string()))])),
        ..Default::default()
    };
    vec![
        row("display", "solid", &config.preview_display, "Preview: solid", "Vorschau: Flächen"),
        row("display", "wireframe", &config.preview_display, "Preview: wireframe", "Vorschau: Drahtgitter"),
        row("display", "both", &config.preview_display, "Preview: solid and wireframe", "Vorschau: Flächen und Drahtgitter"),
        row("quality", "automatic", &config.preview_quality, "Preview quality: automatic", "Vorschauqualität: automatisch"),
        row("quality", "coarse", &config.preview_quality, "Preview quality: coarse", "Vorschauqualität: grob"),
        row("quality", "fine", &config.preview_quality, "Preview quality: fine", "Vorschauqualität: fein"),
    ]
}

/// 🪜️ The menu inside an opened cluster: the same rows as on the document's graph, every edit naming the level it acts in.
fn level_context_menu_items(registry: &AppActionRegistry, widgets: &[Widget], config: &FlowMainWindowConfig, tree: &flow::neural::Tree, path: &[String], labels: &FlowPlayLabels, view_state: &semio_plugin::ViewModel, hit_node: Option<&str>, nodes: &[String], edges: &[String], empty: bool) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{node_graph_delete_selection_spec, Menu, NodeGraphDeleteDispatch};
    let edit = |id: &str, label: &str, icon: &str, operations: semio_framework_value::DslValue| ContextMenuItemSpec { id: id.into(), label: Some(label.into()), icon: Some(icon.into()), action: Some("nodeGraphEdit".into()), args: Some(semio_plugin::dsl_value!({ "path": path.to_vec(), "operations": operations })), ..Default::default() };
    let mut menu = Menu::of(registry, view_state);
    let prefix: String = path.iter().map(|step| format!("{step}{FLOW_LEVEL_SEPARATOR}")).collect();
    if empty {
        let targets = serde_json::json!(tree.neurons.iter().map(|neuron| serde_json::json!({ "granularity": "node", "id": flow_graph_node_target_id(&format!("{prefix}{}", neuron.id)) })).collect::<Vec<_>>()).to_string();
        menu = menu.item(add_node_item(labels)).item(ContextMenuItemSpec { id: "reorganize".into(), label: Some(semio_plugin::surface_name(view_state.locale, "Reorganize", "Neu anordnen").into()), icon: Some("rotate-cw".into()), action: Some("reorganize".into()), args: Some(semio_plugin::dsl_value!({ "path": path.to_vec() })), ..Default::default() });
        menu = menu.item(ContextMenuItemSpec { id: "select-all".into(), label: Some(semio_plugin::surface_name(view_state.locale, "Select all", "Alles auswählen").into()), icon: Some("square-dashed".into()), action: Some("interactionSelect".into()), args: Some(semio_plugin::dsl_value!({ "domainId": FLOW_INTERACTION_GRAPH, "targets": targets, "merge": "replace", "method": "pick" })), ..Default::default() });
        menu = menu.group("view", |group| preview_mesh_items(config, view_state).into_iter().fold(group, |group, item| group.item(item)));
    }
    if let Some(node_id) = hit_node {
        menu = menu.group("actions", |group| group.item(edit("duplicate-widget", labels.duplicate_widget.as_str(), "copy", semio_plugin::dsl_value!([{ "operation": "duplicate", "nodeIds": [node_id] }]))));
    }
    if let Some(neuron) = hit_node.and_then(|id| tree.neurons.iter().find(|neuron| neuron.id == id && neuron.kind == "primitive.image")) {
        menu = menu.group("actions", |group| group.item(replace_image_item(labels, &neuron.id)));
    }
    if nodes.len() > 1 {
        menu = menu.group("actions", |group| {
            group.item(edit("duplicate-selection", labels.duplicate_widget.as_str(), "copy", semio_plugin::dsl_value!([{ "operation": "duplicate", "nodeIds": nodes }])))
                .item(edit("make-cluster", labels.group_nodes.as_str(), "package", semio_plugin::dsl_value!([{ "operation": "makeCluster", "nodeIds": nodes, "name": "" }])))
        });
    }
    if let Some(neuron) = hit_node.and_then(|id| tree.neurons.iter().find(|neuron| neuron.id == id)) {
        if neuron.tree.is_some() {
            menu = menu.group("actions", |group| group.item(edit("dissolve-cluster", labels.dissolve_cluster.as_str(), "box", semio_plugin::dsl_value!([{ "operation": "dissolveCluster", "nodeId": neuron.id }]))));
        }
        if neuron.tree.is_some() || neuron.kind == semio_framework_artifact_flow_flow::neural::CALL_KIND {
            menu = mode_rows(menu, view_state, function_mode(&neuron.params), "nodeGraphEdit", |mode| semio_plugin::dsl_value!({ "path": path.to_vec(), "operations": [{ "operation": "setNodeParam", "nodeId": neuron.id, "key": "mode", "value": mode }] }));
        }
    }
    let hit = hit_node.map_or(HitFunction::None, |id| hit_function(widgets, Some(tree), id));
    menu = function_rows(menu, view_state, widgets, path, hit, empty, (config.camera.x, config.camera.y));
    if !nodes.is_empty() || !edges.is_empty() {
        let ids: Vec<String> = nodes.iter().map(|id| format!("{prefix}{id}")).collect();
        let all_off = !ids.is_empty() && ids.iter().all(|id| config.preview_off_node_ids.contains(id));
        menu = menu.action("focusSelection").action("clearSelection").group("view", |group| group.item(preview_item(labels, &ids, all_off)));
    }
    let states: Vec<(&str, bool)> = nodes.iter().filter_map(|id| tree.neurons.iter().find(|neuron| neuron.id == *id && neuron.kind != flow::neural::INPUT_KIND && neuron.kind != flow::neural::OUTPUT_KIND)).map(|neuron| (neuron.id.as_str(), flow::neural::disables(&neuron.params))).collect();
    if !states.is_empty() {
        let item = disable_item(view_state, &states, "nodeGraphEdit", |ids, value| semio_plugin::dsl_value!({ "path": path.to_vec(), "operations": ids.iter().map(|id| semio_plugin::dsl_value!({ "operation": "setNodeParam", "nodeId": id.to_string(), "key": "disabled", "value": value })).collect::<Vec<_>>() }));
        menu = menu.group("actions", |group| group.item(item));
    }
    menu.item(node_graph_delete_selection_spec(labels.delete_selection.as_str(), view_state, nodes, edges, NodeGraphDeleteDispatch::Direct)).build()
}

/// 🖱️ On-demand flow node-graph context menu from surface hit-test and selection snapshot.
pub fn flow_context_menu_items(registry: &AppActionRegistry, source: &dyn semio_framework_artifact_flow_flow::FlowSnapshotSource, config: &FlowMainWindowConfig, labels: &FlowPlayLabels, view_state: &semio_plugin::ViewModel, surface: Option<&semio_plugin::ContextMenuSurfaceTarget>) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{node_graph_delete_selection_spec, Menu, NodeGraphDeleteDispatch};

    let hits = surface.map_or(&[][..], |target| target.hits.as_slice());
    let groups = surface.map_or(&[][..], |target| target.selection.as_slice());
    let nodes: Vec<String> = groups.iter().filter(|group| group.domain == "node").flat_map(|group| group.ids.iter().cloned()).collect();
    let edges: Vec<String> = groups.iter().filter(|group| group.domain == "edge").flat_map(|group| group.ids.iter().cloned()).collect();
    let has_selection = !nodes.is_empty() || !edges.is_empty();
    let all_preview_off = !nodes.is_empty() && nodes.iter().all(|id| config.preview_off_node_ids.contains(id));
    let is_image = nodes.len() == 1
        && source.widgets().iter().any(|widget| match widget {
            Widget::InputImage { id, .. } => id == &nodes[0],
            _ => false,
        });
    let primary = hits.first();
    let hit_node = primary.filter(|hit| hit.domain == "node").map(|hit| hit.id.as_str());
    let path = config.cluster_view().path;
    if let Some(tree) = cluster_tree(source.widgets(), &path) {
        return level_context_menu_items(registry, source.widgets(), config, tree, &path, labels, view_state, hit_node, &nodes, &edges, hits.is_empty());
    }

    {
        let mut menu = Menu::of(registry, view_state);
        if hits.is_empty() {
            menu = menu
                .item(add_node_item(labels))
                .action("selectAll")
                .group("transform", |m| m.command("reorganize"))
                .group("view", |m| preview_mesh_items(config, view_state).into_iter().fold(m, |m, item| m.item(item)));
        }
        if let Some(node_id) = hit_node {
            menu = menu.group("actions", |m| {
                m.item(ContextMenuItemSpec {
                    id: "duplicate-widget".into(),
                    label: Some(labels.duplicate_widget.into()),
                    icon: Some("copy".into()),
                    action: Some("duplicateWidget".into()),
                    args: Some(semio_plugin::dsl_value!({ "widgetId": node_id })),
                    ..Default::default()
                })
            });
            if is_image {
                menu = menu.group("actions", |m| m.item(replace_image_item(labels, node_id)));
            }
        }
        if nodes.len() > 1 {
            menu = menu.group("actions", |m| {
                m.item(ContextMenuItemSpec { id: "duplicate-selection".into(), label: Some(labels.duplicate_widget.into()), icon: Some("copy".into()), action: Some("nodeGraphEdit".into()), args: Some(semio_plugin::dsl_value!({ "operations": [{ "operation": "duplicate", "nodeIds": nodes }] })), ..Default::default() })
                    .item(ContextMenuItemSpec { id: "make-cluster".into(), label: Some(labels.group_nodes.into()), icon: Some("package".into()), action: Some("nodeGraphEdit".into()), args: Some(semio_plugin::dsl_value!({ "operations": [{ "operation": "makeCluster", "nodeIds": nodes, "name": "" }] })), ..Default::default() })
            });
        }
        if let Some(node_id) = hit_node.filter(|id| source.widgets().iter().any(|widget| matches!(widget, Widget::Cluster { id: cluster, .. } if cluster.as_str() == *id))) {
            menu = menu.group("actions", |m| m.item(ContextMenuItemSpec { id: "dissolve-cluster".into(), label: Some(labels.dissolve_cluster.into()), icon: Some("box".into()), action: Some("nodeGraphEdit".into()), args: Some(semio_plugin::dsl_value!({ "operations": [{ "operation": "dissolveCluster", "nodeId": node_id }] })), ..Default::default() }));
        }
        if let Some((node_id, current)) = hit_node.and_then(|id| function_widget_mode(source, id).map(|mode| (id, mode))) {
            menu = mode_rows(menu, view_state, current, "patchFlowWidgets", |mode| semio_plugin::dsl_value!({ "widgetIds": [node_id], "field": "mode", "value": mode }));
        }
        if let Some((node_id, tree)) = hit_node.and_then(|id| cluster_tree(source.widgets(), &[id.to_string()]).map(|tree| (id, tree))) {
            menu = port_rows(menu, view_state, tree, node_id);
        }
        let hit = hit_node.map_or(HitFunction::None, |id| hit_function(source.widgets(), None, id));
        menu = function_rows(menu, view_state, source.widgets(), &[], hit, hits.is_empty(), (config.camera.x, config.camera.y));
        if has_selection {
            menu = menu.action("focusSelection").action("clearSelection").group("view", |m| m.item(preview_item(labels, &nodes, all_preview_off)));
        }
        let states: Vec<(&str, bool)> = nodes.iter().filter_map(|id| widget_disabled(source.widgets(), id).map(|off| (id.as_str(), off))).collect();
        if !states.is_empty() {
            let item = disable_item(view_state, &states, "patchFlowWidgets", |ids, value| semio_plugin::dsl_value!({ "widgetIds": ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(), "field": "disabled", "value": value }));
            menu = menu.group("actions", |m| m.item(item));
        }
        menu.item(node_graph_delete_selection_spec(labels.delete_selection.as_str(), view_state, &nodes, &edges, NodeGraphDeleteDispatch::Direct)).build()
    }
}
//#endregion 🔖️ContextMenu

/// 🧮️ The composed content child this document names, read in place for a bounded scan — `None` unless it is
/// composed as `s.stdio.semio@v1/flow`. Every retained scan reads it, never the parent's working-scene owner
/// (see [`crate::flow_composed_snapshot`]).
pub fn flow_content_child<'a>(snapshot: &FlowSnapshot, children: &'a semio_plugin::ChildContentView) -> Option<store::os_store::snapshot_read::SnapshotReadRef<'a, SemioFlowSnapshot>> {
    let child_id = &snapshot.content.child_id;
    let dialect = children.dialect("content", child_id)?;
    if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "flow" {
        return None;
    }
    children.typed_read::<SemioFlowSnapshot>("content", child_id).ok()
}
