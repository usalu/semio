//! 🔍️ Generation3d play app panel — the selection inspector.

use semio_s_artifact_procedural_3d_io_text::value::widget_input_literal;
use semio_s_artifact_procedural_3d_io_text::value::widget_input_of_literal_as;
use semio_s_artifact_procedural_3d_terminology::Generation3dLabels;
use semio_s_artifact_procedural_3d_model::GENERATION_3D_PLAY_APP_ID;
use semio_s_artifact_procedural_3d_model::{graph_port_id, widget_id, GraphTargetKind};
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, SynapseSpec, Widget};
use semio_framework_artifact_flow_flow::neural::Value;
use semio_framework_value::ToValue as _;
use semio_plugin::plugin_app_close_prelude::{input, InputKind, Trigger, UiAssemblyResult, UiListBuilder, UiValue};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item;
use semio_plugin::ActionFactory;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const GENERATION_3D_PLAY_BODY_INSPECTION: &str = "procedural.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(GENERATION_3D_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(host_snapshot: &FlowHostSnapshot, selected_node_ids: &[String], labels: &Generation3dLabels, windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, terminology: semio_ui_locale::Terminology, export_meshes: &dyn Fn(&str) -> Option<Vec<semio_plugin::MeshData>>, eval_json: &str, status_json: &str, source_revision:Option<&str>, is_hovered: &dyn Fn(&str) -> bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    if selected_node_ids.is_empty() {
        return PanelTreeBuilder::new("procedural-play-inspector")?
            .section(
                "procedural-play-inspector.empty",
                Some(semio_s_procedural_core_semantic_ui::ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?),
                true,
                semio_plugin::ui_node_list([
                    tree_item("procedural-play-inspector.schema", format!("{} {}", labels.schema_prefix.as_str(), host_snapshot.schema)),
                    tree_item("procedural-play-inspector.widgets", format!("{} {}", labels.widgets_prefix.as_str(), host_snapshot.widgets.len())),
                ])?,
            )?
            .build();
    }
    if selected_node_ids.len() > 1 {
        return PanelTreeBuilder::new("procedural-play-inspector")?.window_indexed_section(windows, "procedural-play-inspector.selection", Some(semio_s_procedural_core_semantic_ui::ui_label(labels.widget_group.as_str())?), true, selected_node_ids.len(), |index| {
            let selected_id = &selected_node_ids[index];
            let prefix = format!("procedural-play-inspector.selection.{index}");
            let fields = if let Some(widget) = host_snapshot.widgets.iter().find(|widget| widget_id(widget) == selected_id) {
                widget_fields(host_snapshot, selected_id, widget, &prefix, labels, windows, locale, terminology, export_meshes, eval_json, status_json, source_revision,is_hovered)?
            } else { semio_plugin::ui_node_list([tree_item(&format!("{prefix}.none"), labels.no_selection.as_str())])? };
            semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(selected_id)?).try_id(&prefix).and_then(|row| row.try_children(fields).map_err(|error| error.builder)).map_err(|_| ()).and_then(|row| row.try_build().map_err(|_| ())).map_err(|()| semio_plugin::PluginAssemblyError::new("ui.inspection.selection", "fixed UI selection admission failed"))
        })?.build();
    }
    let selected_id = &selected_node_ids[0];
    let Some(widget) = host_snapshot.widgets.iter().find(|entry| widget_id(entry) == selected_id) else {
        return PanelTreeBuilder::new("procedural-play-inspector")?
            .section("procedural-play-inspector.empty", Some(semio_s_procedural_core_semantic_ui::ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, semio_plugin::ui_node_list([tree_item("procedural-play-inspector.none", labels.no_selection.as_str())])?)?
            .build();
    };
    let fields = widget_fields(host_snapshot, selected_id, widget, "procedural-play-inspector", labels, windows, locale, terminology, export_meshes, eval_json, status_json, source_revision,is_hovered)?;
    PanelTreeBuilder::new("procedural-play-inspector")?.section("procedural-play-inspector.widget", Some(semio_s_procedural_core_semantic_ui::ui_label(labels.widget_group.as_str())?), true, fields)?.build()
}

/// 📣️ What one node's evaluation adjusted, as the line of its footer in `locale`.
fn notice_text(entry: &semio_framework_pack_json::Value, locale: &str) -> Option<String> {
    let notices = entry.get("out")?.get(semio_framework_diagnostic::notice::NOTICES_KEY)?;
    semio_framework_diagnostic::notice::notice_line(&semio_framework_diagnostic::notice::read_notices(&semio_framework_pack_json::to_dsl_value(notices)), locale)
}

fn highlight_inspector_node(mut node: semio_plugin::BuiltNode, highlighted: bool) -> semio_plugin::BuiltNode {
    node.style.highlighted = highlighted;
    node
}

/// 🎯️ Each selected widget retains an independent key namespace and absolute mutation target.
fn widget_fields(host_snapshot: &FlowHostSnapshot, selected_id: &str, widget: &Widget, prefix: &str, labels: &Generation3dLabels, windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, terminology: semio_ui_locale::Terminology, export_meshes: &dyn Fn(&str) -> Option<Vec<semio_plugin::MeshData>>, eval_json: &str, status_json: &str, source_revision:Option<&str>, is_hovered: &dyn Fn(&str) -> bool) -> UiAssemblyResult<semio_plugin::UiFixedList<semio_plugin::BuiltNode>> {
    let mut fields = semio_plugin::UiFixedList::default();
    fields
        .try_push(tree_item(&format!("{prefix}.id"), format!("{}: {}", labels.id_field.as_str(), widget_id(widget)))?)
        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    if let Widget::InputSlider { value, min, max, step, .. } = widget {
        let widget_ids = ui_value_list([semio_s_procedural_core_semantic_ui::ui_value_text(selected_id)?])?;
        let action_args = semio_s_procedural_core_semantic_ui::ui_value_map([("field", semio_s_procedural_core_semantic_ui::ui_value_text("value")?), ("widgetIds", widget_ids)])?;
        let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("patchFlowWidgets", Some(action_args))?;
        let control = semio_ui_contract::slider(*value)
            .min(*min)
            .max(*max)
            .step(*step)
            .try_label(labels.value_field.as_str()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control-label", "fixed UI input admission failed"))?
            .try_id(&format!("{prefix}.value.input"))
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control-id", "fixed UI inspector admission failed"))?;
        let control = match args {
            Some(args) => control.try_on_with(Trigger::Change, action, args),
            None => control.try_on(Trigger::Change, action),
        };
        let control = control
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control-binding", "fixed UI inspector admission failed"))?
            .try_build()
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control", "fixed UI inspector admission failed"))?;
        let target = graph_port_id(selected_id, "number", false);
        let row = inspector_hover_row(&format!("{prefix}.value"), labels.value_field.as_str(), Some((GraphTargetKind::Handle, &target)))?
            .try_children([control])
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field-child", "fixed UI inspector admission failed"))?
            .try_build()
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field", "fixed UI inspector admission failed"))?;
        fields.try_push(highlight_inspector_node(row, is_hovered(&target))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        fields
            .try_push(tree_item(&format!("{prefix}.range"), format!("{}: {min}..{max}", labels.range_field.as_str()))?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    }
    if let Widget::InputNote { text, .. } = widget {
        let row = if semio_s_artifact_procedural_3d_set_widget_input::mesh_source_text(host_snapshot, selected_id, "text").is_ok() { mesh_source_input_at(windows, &format!("{prefix}.mesh"), selected_id, "text", text, labels, false)? }
        else { editable_text_input(windows, locale, &format!("{prefix}.note"), labels.value_field.as_str(), selected_id, "text", None, text, false)? };
        fields.try_push(highlight_inspector_node(row, is_hovered(&graph_port_id(selected_id, "text", false)))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    }
    if let Widget::Neuron { neuron_kind, params, .. } = widget {
        fields
            .try_push(tree_item(&format!("{prefix}.neuron-kind"), semio_s_artifact_procedural_3d_terminology::generation3d_catalogue_name(labels, neuron_kind, neuron_kind))?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        let infos = semio_os_flow::flow_neuron_kind_infos_ref();
        if let Some(info) = infos.get().get(neuron_kind) {
            for port in &info.inputs {
                let key = format!("{prefix}.input.{}", port.name);
                let target = graph_port_id(selected_id, &port.name, true);
                let hover = Some((GraphTargetKind::Handle, target.as_str()));
                let highlighted = is_hovered(&target);
                let highlight = |node| highlight_inspector_node(node, highlighted);
                let read_only = |text: String| inspector_hover_row(&key, text, hover)?
                    .highlighted(highlighted).try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"));
                let label = semio_s_artifact_procedural_3d_terminology::generation3d_input_name(labels, &port.name, port.label.as_deref().unwrap_or(&port.name));
                if neuron_kind == "brep.mesh.construct" && port.name == "data" {
                    let row = match semio_s_artifact_procedural_3d_set_widget_input::mesh_source_text(host_snapshot, selected_id, "data") {
                        Ok((_, _, text)) => mesh_source_input_at(windows, &format!("{prefix}.mesh"), selected_id, "data", &text, labels, true)?,
                        Err(_) => read_only(labels.input_connect_hint.as_str().into())?,
                    };
                    fields.try_push(highlight(row)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                    continue;
                }
                if let Some(connection) = host_snapshot.synapses.iter().find(|synapse| synapse.to == *selected_id && synapse.to_port == port.name) {
                    fields.try_push(highlight(connected_source(&key, label, connection, labels)?)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                    continue;
                }
                let current = params.get(&port.name).or(port.default.as_ref());
                let schema = current.and_then(Value::as_dictionary).and_then(|dictionary| dictionary.schema()).or_else(|| port.value_types.first().map(String::as_str)).unwrap_or("");
                let value = current.map(|value| value.to_value());
                if neuron_kind == "brep.brep" && matches!(port.name.as_str(), "sourceHandle" | "edgeLabels" | "faceLabels") {
                    let text = value.as_ref().and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_str);
                    let row = if port.name == "sourceHandle" {
                        read_only(format!("{label}: {}", text.filter(|text| !text.is_empty() && text.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES / 2).unwrap_or(labels.input_value_unavailable.as_str())))?
                    } else if let Some(value) = text.and_then(|text| semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).filter(|value| value.as_array().is_some()) {
                        reflected_output(windows, locale, &key, label, &value, 0, labels, hover, highlighted)?
                    } else { read_only(format!("{label}: {}", labels.input_value_unavailable.as_str()))? };
                    fields.try_push(highlight(row)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                    continue;
                }
                if port.cardinality.is_collection() {
                    let schema = value.as_ref().and_then(|value| value.get("0")).and_then(|value| value.get("$schema")).and_then(semio_framework_value::DslValue::as_str).filter(|schema| port.item_types.iter().any(|declared| declared == schema)).or_else(|| port.item_types.first().map(String::as_str)).unwrap_or("");
                    let items = match value.as_ref() {
                        Some(value) => widget_input_of_literal_as(value, schema).and_then(|value| value.items()),
                        None => semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue::collection(schema, Vec::new()).and_then(|value| value.items()),
                    };
                    let row = if let Some(items) = items { collection_input(windows, locale, &key, label, selected_id, &port.name, &items, &port.cardinality, labels, highlighted)? } else { read_only(format!("{label}: {}", labels.input_connect_hint.as_str()))? };
                    fields.try_push(highlight(row)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                } else if matches!(schema, "point" | "vector") {
                    fields.try_push(highlight(coordinate_input(&key, label, selected_id, &port.name, None, None, value.as_ref())?))
                        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "coordinate field admission failed"))?;
                } else if schema == "plane" {
                    for (part, part_label) in [("origin", labels.input_name_origin.as_str()), ("normal", labels.input_name_normal.as_str())] {
                        let field = coordinate_input(&format!("{key}.{part}"), &format!("{label} {part_label}"), selected_id, &port.name,
                            Some(part), None, value.as_ref().and_then(|value| value.get(part)))?;
                        fields.try_push(highlight(field)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "plane field admission failed"))?;
                    }
                } else if matches!(schema, "number" | "text" | "boolean") {
                    let atom = value.as_ref().map(|value| value.get("value").unwrap_or(value));
                    let row = if schema == "text" {
                        editable_text_input(windows, locale, &key, label, selected_id, &port.name, None, atom.and_then(semio_framework_value::DslValue::as_str).unwrap_or_default(), true)?
                    } else {
                        let value = atom.map(semio_framework_pack_json::to_json_string).unwrap_or_default();
                        editable_input(&key, label, selected_id, &port.name, None, &value, (schema == "number").then_some(InputKind::Number))?
                    };
                    fields.try_push(highlight(row)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                } else {
                    fields.try_push(read_only(format!("{label}: {}", labels.input_connect_hint.as_str()))?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
                }
            }
            let evaluation = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
            let statuses = semio_framework_pack_json::parse(status_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
            let entry = evaluation.as_ref().and_then(|value| value.get(selected_id));
            let status = statuses.as_ref().and_then(|value| value.get(selected_id)).and_then(|value| value.get("status")).and_then(semio_framework_pack_json::Value::as_str);
            let error = entry.and_then(|entry| entry.get("error"))
                .or_else(|| statuses.as_ref().and_then(|value| value.get(selected_id)).and_then(|value| value.get("message")))
                .or_else(|| evaluation.as_ref().and_then(|value| value.get("error")))
                .and_then(semio_framework_pack_json::Value::as_str);
            if let Some(message) = error {
                let message = semio_framework_pack_json::Value::String(message.into());
                let row = reflected_output(windows, locale, &format!("{prefix}.error"), labels.mesh_output_error.as_str(), &message, 0, labels, None, false)?;
                fields.try_push(row).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.outputs", "fixed UI output admission failed"))?;
            }
            if let Some(line) = entry.and_then(|entry| notice_text(entry, locale.as_str())).filter(|_| error.is_none()) {
                let line = semio_framework_pack_json::Value::String(line);
                let row = reflected_output(windows, locale, &format!("{prefix}.notice"), labels.mesh_output_adjusted.as_str(), &line, 0, labels, None, false)?;
                fields.try_push(row).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.outputs", "fixed UI output admission failed"))?;
            }
            for port in &info.outputs {
                let key = format!("{prefix}.output.{}", port.name);
                let label = semio_s_artifact_procedural_3d_terminology::generation3d_input_name(labels, &port.name, port.label.as_deref().unwrap_or(&port.name));
                let value = entry.and_then(|entry| entry.get("out")).and_then(|outputs| outputs.get(&port.name));
                let graph_target = graph_port_id(selected_id, &port.name, false);
                let hover = Some((GraphTargetKind::Handle, graph_target.as_str()));
                let status_text = if error.is_some() || status == Some("error") { Some(labels.mesh_output_error.as_str()) }
                    else if matches!(status, Some("stale" | "queued" | "computing" | "blocked")) { Some(labels.mesh_output_stale.as_str()) }
                    else { None };
                let row = if let (None, Some(value)) = (status_text, value) {
                    reflected_output(windows, locale, &key, label, value, 0, labels, hover, is_hovered(&graph_target))?
                } else {
                    let text = status_text.unwrap_or(labels.input_value_unavailable.as_str());
                    inspector_hover_row(&key, format!("{label}: {text}"), hover)?
                        .highlighted(is_hovered(&graph_target)).try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.outputs", "fixed UI output admission failed"))?
                };
                fields.try_push(row).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.outputs", "fixed UI output admission failed"))?;
                if let Some(value)=value{if let Some(actions)=analysis_actions(&key,label,selected_id,port,value,status,source_revision,labels)?{fields.try_push(actions).map_err(|_|semio_plugin::PluginAssemblyError::new("ui.inspection.analysis","fixed UI analysis admission failed"))?;}}
            }
        }
    }
    if let Widget::Variable { name, schema, .. } = widget {
        fields
            .try_push(editable_item_with_facet(&format!("{prefix}.variable-name"), labels.input_variable_name.as_str(), selected_id, "name", None, None, Some("variableName"), name, Some(InputKind::Text))?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        fields
            .try_push(editable_item_with_facet(&format!("{prefix}.variable-schema"), labels.input_variable_type.as_str(), selected_id, "schema", None, None, Some("variableSchema"), schema, Some(InputKind::Text))?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        let evaluation = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
        let output = evaluation.as_ref().and_then(|evaluation| evaluation.get(selected_id)).and_then(|entry| entry.get("out")).and_then(semio_framework_pack_json::Value::as_object).and_then(|outputs| outputs.iter().next());
        let key = format!("{prefix}.variable-value");
        let label = labels.value_field.as_str();
        let row = if let Some((port, value)) = output {
            let target = graph_port_id(selected_id, port, false);
            reflected_output(windows, locale, &key, label, value, 0, labels, Some((GraphTargetKind::Handle, &target)), is_hovered(&target))?
        } else {
            tree_item(&key, format!("{label}: {}", labels.input_value_unavailable.as_str()))?
        };
        fields.try_push(row).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    }
    if matches!(widget, Widget::OutputPreview { .. }) {
        let evaluation = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
        let entry = evaluation.as_ref().and_then(|evaluation| evaluation.get(selected_id));
        let value = ["in", "out"].into_iter().find_map(|side| entry?.get(side).filter(|value| value.as_object().is_some_and(|channels| channels.iter().next().is_some())));
        let key = format!("{prefix}.value");
        let label = labels.value_field.as_str();
        let row = match value {
            Some(value) => reflected_output(windows, locale, &key, label, value, 0, labels, None, false)?,
            None => tree_item(&key, format!("{label}: {}", labels.input_value_unavailable.as_str()))?,
        };
        fields.try_push(row).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    }
    if let Widget::OutputAction { action, .. } = widget {
        fields
            .try_push(tree_item(&format!("{prefix}.action"), format!("{}: {action}", labels.value_field.as_str()))?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
    }
    if let Widget::OutputExport { format, .. } = widget {
        let meshes = export_meshes(selected_id);
        let export_ready = meshes.is_some();
        fields
            .try_push(export_format_input_at(&format!("{prefix}.export-format"), selected_id, format, labels, locale, terminology)?)
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        fields.try_push(export_connected_button_at(&format!("{prefix}.export-connected"), selected_id, format, labels, export_ready)?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        if !export_ready { fields.try_push(tree_item(&format!("{prefix}.export-pending"), labels.input_export_pending.as_str())?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?; }
        for diagnostic in semio_s_artifact_procedural_3d_io::document_io::format_diagnostics(meshes.as_deref().unwrap_or(&[]), format) {
            fields.try_push(tree_item(&format!("{prefix}.export-loss.{}", diagnostic.code), diagnostic.label.resolve(terminology, locale).to_string())?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.fields", "fixed UI inspector admission failed"))?;
        }
    }
    Ok(fields)
}
//#endregion 🔖️Render

//#region 🧪️Tests

/// 🔌️ Connected input navigation uses the existing framework graph-selection event.
fn connected_source(key: &str, label: &str, connection: &SynapseSpec, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let source = &connection.from;
    let port = &connection.from_port;
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.source", "fixed UI source admission failed");
    let targets = semio_s_artifact_procedural_3d_mode_edit::windows::flow::graph_targets_json(GraphTargetKind::Node, source);
    let args = semio_s_procedural_core_semantic_ui::ui_value_map([("domainId", semio_s_procedural_core_semantic_ui::ui_value_text("graph")?), ("targets", semio_s_procedural_core_semantic_ui::ui_value_text(&targets)?), ("merge", semio_s_procedural_core_semantic_ui::ui_value_text("replace")?), ("method", semio_s_procedural_core_semantic_ui::ui_value_text("pick")?)])?;
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("interactionSelect", Some(args))?;
    let button = semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(&format!("{}: {source}", labels.input_inspect_source.as_str()))?).try_id(format!("{key}.source")).map_err(|_| error())?;
    let button = match args {Some(args)=>button.try_on_with(Trigger::Activate, action, args),None=>button.try_on(Trigger::Activate, action)}.map_err(|_| error())?.try_build().map_err(|_| error())?;
    let target = graph_port_id(&connection.to, &connection.to_port, true);
    inspector_hover_row(key, format!("{label}: {} ({source}.{port})", labels.input_connected.as_str()), Some((GraphTargetKind::Handle, &target)))?
        .try_child(button).map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 📏️ Current typed outputs offer only genuine registry analysis endpoints through AddWidget.
fn analysis_actions(key:&str,label:&str,widget:&str,port:&semio_os_flow::neural::ChannelSpec,value:&semio_framework_pack_json::Value,status:Option<&str>,revision:Option<&str>,labels:&Generation3dLabels)->UiAssemblyResult<Option<semio_plugin::BuiltNode>>{
    if status!=Some("ok")||port.cardinality.is_collection(){return Ok(None)}
    let Some(revision)=revision.filter(|revision|revision.len()==64&&revision.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte)))else{return Ok(None)};
    let Some(schema)=value.get("$schema").and_then(semio_framework_pack_json::Value::as_str).filter(|schema|matches!(*schema,"geometry"|"mesh")&&port.value_types.iter().any(|kind|kind==schema))else{return Ok(None)};
    if value.get(if schema=="geometry"{"handle"}else{"data"}).and_then(semio_framework_pack_json::Value::as_str).is_none_or(str::is_empty){return Ok(None)}
    let error=||semio_plugin::PluginAssemblyError::new("ui.inspection.analysis","fixed UI analysis admission failed");
    let infos=semio_os_flow::flow_neuron_kind_infos_ref();let mut count=0;let mut row=semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(&format!("{}: {label}",labels.input_analyze.as_str()))?).try_id(format!("{key}.analysis")).map_err(|_|error())?;
    for operation in ["brep.measure.volume","brep.measure.area","brep.measure.length","brep.measure.centerOfMass","brep.measure.boundingBox","brep.measure.validate","brep.mesh.analyze"]{
        let Some(target)=infos.get().get(operation).and_then(|info|info.inputs.iter().find(|input|input.value_types.iter().any(|kind|kind==schema)))else{continue};
        let name=semio_s_artifact_procedural_3d_terminology::generation3d_catalogue_name(labels,operation,operation);let args=semio_s_procedural_core_semantic_ui::ui_value_map([("kind",semio_s_procedural_core_semantic_ui::ui_value_text("neuron")?),("neuronKind",semio_s_procedural_core_semantic_ui::ui_value_text(operation)?),("sourceWidget",semio_s_procedural_core_semantic_ui::ui_value_text(widget)?),("sourcePort",semio_s_procedural_core_semantic_ui::ui_value_text(&port.name)?),("targetPort",semio_s_procedural_core_semantic_ui::ui_value_text(&target.name)?),("sourceRevision",semio_s_procedural_core_semantic_ui::ui_value_text(revision)?)])?;
        let(action,args)=ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("addWidget",Some(args))?;let button=semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(&format!("{}: {name}",labels.input_analyze.as_str()))?).try_id(format!("{key}.analysis.{operation}")).map_err(|_|error())?;let button=match args{Some(args)=>button.try_on_with(Trigger::Activate,action,args),None=>button.try_on(Trigger::Activate,action)}.map_err(|_|error())?.try_build().map_err(|_|error())?;row=row.try_child(button).map_err(|_|error())?;count+=1;
    }
    if count==0{return Ok(None)}Ok(Some(row.try_build().map_err(|_|error())?))
}

/// 🧭️ Groups the three components and binds each axis to its absolute document edit.
fn coordinate_input(key: &str, label: &str, widget: &str, channel: &str, part: Option<&str>, index: Option<usize>, value: Option<&semio_framework_value::DslValue>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_s_procedural_core_semantic_ui::{ui_label, ui_text, ui_value_map, ui_value_text};
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.coordinates", "coordinate group admission failed");
    let factory = ActionFactory::new(GENERATION_3D_PLAY_APP_ID);
    let group = semio_ui_contract::vector_input(ui_label(label)?).commit(ui_text("blur")?)
        .try_id(format!("{key}.coordinates")).map_err(|_| error())?;
    let target = graph_port_id(widget, channel, true);
    let mut group = semio_s_artifact_procedural_3d_mode_edit::windows::flow::bind_graph_hover(group, &factory, GraphTargetKind::Handle, &target)?;
    for axis in ["x", "y", "z"] {
        let component = part.map_or_else(|| axis.to_owned(), |part| format!("{part}.{axis}"));
        let mut fields = vec![("widgetId", ui_value_text(widget)?), ("channel", ui_value_text(channel)?), ("component", ui_value_text(&component)?)];
        if let Some(index) = index {
            fields.extend([("operation", ui_value_text("set")?), ("index", UiValue::Number(index as f64))]);
        }
        let (action, args) = factory.action("setWidgetInput", Some(ui_value_map(fields)?))?;
        let fallback = if part == Some("normal") && axis == "z" { 1.0 } else { 0.0 };
        let number = value.and_then(|v| v.get(axis)).and_then(semio_framework_value::DslValue::as_f64).unwrap_or(fallback);
        group = group.try_axis(&format!("{key}.{axis}.input"), ui_label(&format!("{label} {axis}"))?, number, |field| {
            match args {
                Some(args) => field.try_on_with(Trigger::Commit, action, args),
                None => field.try_on(Trigger::Commit, action),
            }.map_err(|(field, _)| field)
        }).map_err(|_| error())?;
    }
    group.try_build().map_err(|_| error())
}

fn editable_input(key: &str, label: &str, widget: &str, channel: &str, component: Option<&str>, value: &str, kind: Option<InputKind>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    editable_item(key, label, widget, channel, component, None, value, kind)
}

/// 🎚️ A scalar or ordered item commits through the same absolute input mutation.
fn editable_item(key: &str, label: &str, widget: &str, channel: &str, component: Option<&str>, index: Option<usize>, value: &str, kind: Option<InputKind>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    editable_item_with_facet(key, label, widget, channel, component, index, None, value, kind)
}

/// 🧬️ Explicit widget facets keep metadata separate from operator port semantics.
fn editable_item_with_facet(key: &str, label: &str, widget: &str, channel: &str, component: Option<&str>, index: Option<usize>, facet: Option<&str>, value: &str, kind: Option<InputKind>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut fields = vec![("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("channel", semio_s_procedural_core_semantic_ui::ui_value_text(channel)?)];
    if let Some(component) = component { fields.push(("component", semio_s_procedural_core_semantic_ui::ui_value_text(component)?)); }
    if let Some(index) = index { fields.push(("index", UiValue::Number(index as f64))); fields.push(("operation", semio_s_procedural_core_semantic_ui::ui_value_text("set")?)); }
    if let Some(facet) = facet { fields.push(("facet", semio_s_procedural_core_semantic_ui::ui_value_text(facet)?)); }
    let target = facet.is_none().then(|| graph_port_id(widget, channel, true));
    editable_field(key, label, value, kind, fields, target.as_deref())
}

/// 🎛️ One retained action binding drives the existing labeled input control.
fn editable_field(key: &str, label: &str, value: &str, kind: Option<InputKind>, fields: Vec<(&'static str, UiValue)>, target: Option<&str>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(semio_s_procedural_core_semantic_ui::ui_value_map(fields)?))?;
    let control = if kind.is_none() {
        let control = semio_ui_contract::toggle(value == "true").appearance(semio_ui_contract::ToggleAppearance::Checkbox).try_id(format!("{key}.input")).and_then(|control| control.try_label(label)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control", "fixed UI input admission failed"))?;
        match args { Some(args) => control.try_on_with(Trigger::Change, action, args), None => control.try_on(Trigger::Change, action) }.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.binding", "fixed UI input admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control", "fixed UI input admission failed"))?
    } else {
    let control = input(kind.unwrap()).value(semio_s_procedural_core_semantic_ui::ui_text(value.to_string())?).commit(semio_s_procedural_core_semantic_ui::ui_text("blur")?).try_id(format!("{key}.input")).and_then(|control| control.try_label(label)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control", "fixed UI input admission failed"))?;
    let control = match args { Some(args) => control.try_on_with(Trigger::Commit, action, args), None => control.try_on(Trigger::Commit, action) }.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.binding", "fixed UI input admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.control", "fixed UI input admission failed"))?;
    control
    };
    inspector_hover_row(key, label, target.map(|id| (GraphTargetKind::Handle, id)))?.try_children([control])
        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field", "fixed UI field admission failed"))?
        .try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field", "fixed UI field admission failed"))
}

/// 📝️ Preserves a text input's exact source and publishes an owned edit through the shared control.
fn editable_text_input(windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, key: &str, label: &str, widget: &str, channel: &str, index: Option<usize>, text: &str, incoming: bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_s_procedural_core_semantic_ui as ui;
    let target = graph_port_id(widget, channel, incoming);
    let hover = Some((GraphTargetKind::Handle, target.as_str()));
    let row = inspector_hover_row(key, label, hover)?;
    let carrier_nodes = if text.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES { 0 } else { semio_plugin::paged_text_carrier_nodes(text) };
    if text.len() > semio_s_artifact_procedural_3d_set_widget_input::MAX_WIDGET_INPUT_TEXT_BYTES || !windows.try_debit_unreserved(carrier_nodes) {
        return ui::windowed_read_only_text(windows, row, key, text, locale, |page| inspector_hover_row(page, page, hover));
    }
    let mut args = vec![("widgetId", ui::ui_value_text(widget)?), ("channel", ui::ui_value_text(channel)?)];
    if let Some(index) = index {
        args.push(("index", UiValue::Number(index as f64)));
        args.push(("operation", ui::ui_value_text("set")?));
    }
    let control = ui::retained_text_control(&format!("{key}.input"), label, InputKind::LongText, text, GENERATION_3D_PLAY_APP_ID, "setWidgetInput", ui::ui_value_map(args)?)?;
    row.try_child(control).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field", "fixed UI field admission failed"))?
        .try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.field", "fixed UI field admission failed"))
}

/// 📤️ Export format options come from the artifact's owning document codecs.
fn export_format_input_at(key: &str, widget: &str, format: &str, labels: &Generation3dLabels, locale: semio_ui_locale::Locale, terminology: semio_ui_locale::Terminology) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let args = semio_s_procedural_core_semantic_ui::ui_value_map([("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("channel", semio_s_procedural_core_semantic_ui::ui_value_text("format")?), ("facet", semio_s_procedural_core_semantic_ui::ui_value_text("exportFormat")?)])?;
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(args))?;
    let mut select = semio_ui_contract::select(semio_s_procedural_core_semantic_ui::ui_text(format)?).try_id(format!("{key}.input")).and_then(|select| select.try_label(labels.input_export_format.as_str())).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-select", "fixed UI select admission failed"))?;
    for format in semio_s_artifact_procedural_3d_io::document_io::EXPORT_FORMATS {
        let label = LocalizedLabel::native(format.label_en, format.label_de).resolve(terminology, locale).to_string();
        select = select.try_item(semio_s_procedural_core_semantic_ui::ui_text(format.id)?, semio_s_procedural_core_semantic_ui::ui_label(&label)?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-option", "fixed UI select admission failed"))?;
    }
    let select = match args { Some(args) => select.try_on_with(Trigger::Change, action, args), None => select.try_on(Trigger::Change, action) }.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-binding", "fixed UI select admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-select", "fixed UI select admission failed"))?;
    semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(labels.input_export_format.as_str())?).try_id(key).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))?.try_children([select]).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))
}

/// 📤️ A connected export uses the existing artifact-owned command and codec roster.
fn export_connected_button_at(key: &str, widget: &str, format: &str, labels: &Generation3dLabels, ready: bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let args = semio_s_procedural_core_semantic_ui::ui_value_map([("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("format", semio_s_procedural_core_semantic_ui::ui_value_text(format)?)])?;
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("exportDocument", Some(args))?;
    let button = semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(labels.input_export_connected.as_str())?).disabled(!ready).try_id(format!("{key}.button")).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-button", "fixed UI button admission failed"))?;
    let button = match args { Some(args) => button.try_on_with(Trigger::Activate, action, args), None => button.try_on(Trigger::Activate, action) }.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-binding", "fixed UI button admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-button", "fixed UI button admission failed"))?;
    semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(labels.input_export_connected.as_str())?).try_id(key).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))?.try_children([button]).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.export-row", "fixed UI row admission failed"))
}

/// 🪞️ Reflected values come from the retained evaluation, bounded to readable scalar or coordinate text.
fn reflected_value(value: &semio_framework_pack_json::Value) -> Option<String> {
    let atom = value.get("value").unwrap_or(value);
    if let Some(text) = atom.as_str() {
        return (text.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES / 2).then(|| text.to_owned());
    }
    let text = if matches!(atom, semio_framework_pack_json::Value::Number(_)) { semio_framework_pack_json::to_string(atom) }
    else if let Some(boolean) = atom.as_bool() { boolean.to_string() }
    else if matches!(value.get("$schema").and_then(semio_framework_pack_json::Value::as_str), Some("point" | "vector")) { format!("({}, {}, {})", value.get("x")?.as_f64()?, value.get("y")?.as_f64()?, value.get("z")?.as_f64()?) }
    else { return None; };
    (text.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES / 2).then_some(text)
}

/// 🪪️ Binds the visible inspector row to its canonical graph target.
fn inspector_hover_row(key: &str, label: impl AsRef<str>, target: Option<(GraphTargetKind, &str)>) -> UiAssemblyResult<semio_ui_contract::TreeItemBuilder> {
    let row = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label.as_ref())?)
        .try_id(key).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.output", "fixed UI inspector row admission failed"))?;
    if let Some((granularity, id)) = target {
        let factory = ActionFactory::new(GENERATION_3D_PLAY_APP_ID);
        return semio_s_artifact_procedural_3d_mode_edit::windows::flow::bind_graph_hover(row, &factory, granularity, id);
    }
    Ok(row)
}

/// 🪞️ Declared evaluated outputs use read-only retained windows without geometry recomputation.
fn reflected_output(windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, key: &str, label: &str, value: &semio_framework_pack_json::Value, depth: usize, labels: &Generation3dLabels, hover: Option<(GraphTargetKind, &str)>, highlighted: bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_framework_pack_json::Value;
    let text_row = |text: &str| inspector_hover_row(key, format!("{label}: {text}"), hover)?.highlighted(highlighted).try_build()
        .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.output", "fixed UI output admission failed"));
    if let Some(text) = reflected_value(value) { return text_row(&text); }
    if let Some(text) = value.as_str() {
        let row = inspector_hover_row(key, label, hover)?.highlighted(highlighted);
        return semio_s_procedural_core_semantic_ui::windowed_read_only_text(windows, row, key, text, locale, |page| {
            inspector_hover_row(page, page, hover).map(|row| row.highlighted(highlighted))
        });
    }
    if depth >= 16 { return text_row(value.get("$schema").and_then(Value::as_str).unwrap_or(labels.input_value_unavailable.as_str())); }
    let array = value.as_array();
    let object: Vec<_> = value.as_object().map(|fields| fields.iter().filter(|(name, _)| *name != "$schema").collect()).unwrap_or_default();
    if array.is_none() && value.as_object().is_none() { return text_row(labels.input_value_unavailable.as_str()); }
    let count = array.map_or(object.len(), Vec::len);
    let row = inspector_hover_row(key, label, hover)?.highlighted(highlighted);
    semio_plugin::tree_window_indexed_item(windows, row, key, true, count, |index| {
        let (name, value) = if let Some(array) = array { ((index + 1).to_string(), &array[index]) } else { let (name, value) = object[index]; (name.to_string(), value) };
        let name = if name.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES / 2 { name } else { (index + 1).to_string() };
        let name = semio_s_artifact_procedural_3d_terminology::generation3d_input_name(labels, &name, &name);
        reflected_output(windows, locale, &format!("{key}.{index}"), name, value, depth + 1, labels, hover, highlighted)
    })
}

/// 🥽️ Indexed polygon data shares the owning text port and retained tree windows.
#[cfg(test)]
fn mesh_source_input(windows: &semio_plugin::TreeWindows<'_>, widget: &str, channel: &str, text: &str, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    mesh_source_input_at(windows, "procedural-play-inspector.mesh", widget, channel, text, labels, true)
}

/// 🪟️ Source topology fields share the selected widget namespace and retained window authority.
fn mesh_source_input_at(windows: &semio_plugin::TreeWindows<'_>, key: &str, widget: &str, channel: &str, text: &str, labels: &Generation3dLabels, incoming: bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let target = graph_port_id(widget, channel, incoming);
    let hover = Some((GraphTargetKind::Handle, target.as_str()));
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.mesh", "fixed UI mesh admission failed");
    let Ok(source) = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject) else {
        return inspector_hover_row(key, labels.mesh_invalid.as_str(), hover)?.try_build().map_err(|_| error());
    };
    let mut group = inspector_hover_row(key, labels.mesh_source.as_str(), hover)?;
    let empty_attributes = semio_framework_pack_json::Value::Object(Default::default());
    for (index, name, label) in [(0, "vertices", labels.input_name_vertices.as_str()), (1, "faces", labels.input_name_faces.as_str()), (2, "attributes", labels.mesh_attributes.as_str()), (3, "materials", labels.mesh_materials.as_str()), (4, "textures", labels.mesh_textures.as_str())] {
        if let Some(value) = source.get(name).or_else(|| matches!(name, "attributes" | "materials" | "textures").then_some(&empty_attributes)) { group = group.try_child(mesh_source_node(windows, &format!("{key}.{index}"), label, widget, channel, &[name.into()], value, &source, labels)?).map_err(|_| error())?; }
    }
    group.try_build().map_err(|_| error())
}

/// 🌳️ Primitive geometry fields bind their exact schema path without exposing JSON text.
fn mesh_source_node(windows: &semio_plugin::TreeWindows<'_>, key: &str, label: &str, widget: &str, channel: &str, path: &[String], value: &semio_framework_pack_json::Value, source: &semio_framework_pack_json::Value, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.mesh", "fixed UI mesh admission failed");
    if path.len() > 16 { return tree_item(key, labels.input_text_too_long.as_str()); }
    if path.len() == 2 && path[0] == "vertices" {
        if let Some([x, y, z]) = value.as_array().map(Vec::as_slice) {
            if let (Some(x), Some(y), Some(z)) = (x.as_f64(), y.as_f64(), z.as_f64()) {
                return mesh_vertex_input(key, label, widget, channel, path, [x, y, z]);
            }
        }
    }
    if matches!(path[0].as_str(), "materials" | "textures") && path.len() == 2 { return mesh_asset_input(windows, key, label, widget, channel, path, value, source, labels); }
    let object_children: Vec<_> = value.as_object().map(|object| object.iter().collect()).unwrap_or_default();
    if value.as_array().is_some() || value.as_object().is_some() {
        let array = value.as_array();
        let editable_array = array.is_some() && (path.len() == 1 || path[0] == "faces" && path.len() == 2 || path[0] == "attributes" && path.last().is_some_and(|name| matches!(name.as_str(), "values" | "indices")));
        let count = array.map_or(object_children.len(), Vec::len);
        let mut group = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
        if path == ["textures"] && count < 256 && windows.is_open(key, true) {
            let name = (1..=257).map(|index| format!("texture{index}")).find(|name| value.get(name).is_none()).unwrap();
            group = group.try_child(mesh_texture_button(&format!("{key}.import"), labels.mesh_import_texture.as_str(), widget, channel, &name)?).map_err(|_| error())?;
        }
        if path == ["materials"] && count < 10_000 && windows.is_open(key, true) {
            let name = (1..=10_001).map(|index| format!("material{index}")).find(|name| value.get(name).is_none()).unwrap();
            group = group.try_child(mesh_source_button(&format!("{key}.add"), labels.mesh_add_material.as_str(), widget, channel, &["materials".into(), name], "add", None, "")?).map_err(|_| error())?;
        }
        if path == ["attributes"] && count < 64 && windows.is_open(key, true) {
            let mut actions = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(format!("{}: {}", labels.input_list_add.as_str(), labels.mesh_attributes.as_str()))?).try_id(format!("{key}.actions")).map_err(|_| error())?;
            for (preset, action_label) in [("uv", labels.mesh_add_uv.as_str()), ("normal", labels.mesh_add_normal.as_str()), ("color", labels.mesh_add_color.as_str()), ("number", labels.mesh_add_number.as_str()), ("text", labels.mesh_add_text.as_str()), ("boolean", labels.mesh_add_boolean.as_str()), ("vector", labels.mesh_add_vector.as_str())] {
                let name = (1..=65).map(|index| if index == 1 { preset.into() } else { format!("{preset}{index}") }).find(|name: &String| value.get(name).is_none()).unwrap_or_else(|| preset.into());
                actions = actions.try_child(mesh_source_button(&format!("{key}.add.{preset}"), action_label, widget, channel, &["attributes".into(), name], "add", None, preset)?).map_err(|_| error())?;
            }
            for (preset, action_label) in [("number", labels.mesh_add_number.as_str()), ("text", labels.mesh_add_text.as_str()), ("boolean", labels.mesh_add_boolean.as_str()), ("vector", labels.mesh_add_vector.as_str())] {
                for (domain, domain_label) in [("face", labels.mesh_face_domain.as_str()), ("edge", labels.mesh_edge_domain.as_str()), ("corner", labels.mesh_corner_domain.as_str())] {
                    let name = (1..=65).map(|index| format!("{preset}{domain}{index}")).find(|name| value.get(name).is_none()).unwrap();
                    actions = actions.try_child(mesh_source_button(&format!("{key}.add.{preset}.{domain}"), &format!("{action_label}: {domain_label}"), widget, channel, &["attributes".into(), name], "add", None, &format!("{preset}/{domain}"))?).map_err(|_| error())?;
                }
            }
            if let Some(materials) = source.get("materials").and_then(semio_framework_pack_json::Value::as_object) {
                let names: Vec<_> = materials.iter().map(|(name, _)| name).collect();
                let assignments_key = format!("{key}.assign");
                let assignments = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(labels.mesh_material_assignment.as_str())?).try_id(&assignments_key).map_err(|_| error())?;
                actions = actions.try_child(semio_plugin::tree_window_indexed_item(windows, assignments, &assignments_key, false, names.len(), |index| {
                    let material = names[index]; let name = (1..=65).map(|index| format!("material{index}")).find(|name| value.get(name).is_none()).unwrap();
                    let button = mesh_source_button(&format!("{key}.assign.{index}"), &format!("{}: {material}", labels.mesh_material_assignment.as_str()), widget, channel, &["attributes".into(), name], "add", None, &format!("material/{material}"))?;
                    semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(material)?).try_id(format!("{key}.assign.{index}.row")).map_err(|_| error())?.try_child(button).map_err(|_| error())?.try_build().map_err(|_| error())
                })?).map_err(|_| error())?;
            }
            group = group.try_child(actions.try_build().map_err(|_| error())?).map_err(|_| error())?;
        }
        if path.first().is_some_and(|name| name == "attributes") && path.len() == 2 {
            let mut name_path = path.to_vec(); name_path.push("name".into());
            group = group.try_child(editable_field(&format!("{key}.name"), labels.input_variable_name.as_str(), &path[1], Some(InputKind::Text), mesh_source_fields(widget, channel, &name_path)?, None)?).map_err(|_| error())?;
            group = group.try_child(mesh_source_button(&format!("{key}.remove"), &format!("{label}: {}", labels.input_list_remove.as_str()), widget, channel, path, "remove", None, "")?).map_err(|_| error())?;
        }
        if editable_array && count < if path.len() == 1 { 100_000 } else { 600_000 } { group = group.try_child(mesh_source_button(&format!("{key}.add"), &format!("{label}: {}", labels.input_list_add.as_str()), widget, channel, path, "add", None, "")?).map_err(|_| error())?; }
        return semio_plugin::tree_window_indexed_item(windows, group, key, true, count, |index| {
            let (name, value) = if let Some(array) = array { (index.to_string(), &array[index]) } else { let (name, value) = object_children[index]; (name.to_string(), value) };
            let mut child_path = path.to_vec(); child_path.push(name.clone());
            let name_label = match name.as_str() { "domain" => labels.mesh_domain.as_str(), "semantic" => labels.mesh_semantic.as_str(), "interpolation" => labels.mesh_interpolation.as_str(), "values" => labels.mesh_values.as_str(), "indices" => labels.mesh_indices.as_str(), _ => &name };
            let child_label = if let Ok(index) = name.parse::<usize>() { format!("{label} {} {}", labels.input_list_item.as_str(), index + 1) } else { format!("{label}: {name_label}") };
            let item_key = format!("{key}.{index}");
            let node = mesh_source_node(windows, &format!("{item_key}.field"), &child_label, widget, channel, &child_path, value, source, labels)?;
            if !editable_array { return Ok(node); }
            let mut row = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(&child_label)?).try_id(&item_key).map_err(|_| error())?.try_child(node).map_err(|_| error())?;
            let minimum = if path == ["vertices"] || path[0] == "faces" && path.len() == 2 { 3 } else if path == ["faces"] { 1 } else { 0 };
            if count > minimum { row = row.try_child(mesh_source_button(&format!("{item_key}.remove"), &format!("{child_label}: {}", labels.input_list_remove.as_str()), widget, channel, &child_path, "remove", None, "")?).map_err(|_| error())?; }
            for (suffix, action_label, destination) in [("up", labels.input_list_up.as_str(), index.checked_sub(1)), ("down", labels.input_list_down.as_str(), (index + 1 < count).then_some(index + 1))] {
                if let Some(destination) = destination { row = row.try_child(mesh_source_button(&format!("{item_key}.{suffix}"), &format!("{child_label}: {action_label}"), widget, channel, &child_path, "move", Some(destination), "")?).map_err(|_| error())?; }
            }
            row.try_build().map_err(|_| error())
        });
    }
    if value.as_str().is_none() && value.as_f64().is_none() && value.as_bool().is_none() { return tree_item(key, label); }
    let text = value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string());
    if text.len() > semio_ui_contract::UI_TEXT_MAX_BYTES || label.len() > semio_ui_contract::UI_TEXT_MAX_BYTES { return tree_item(key, labels.input_text_too_long.as_str()); }
    let fields = mesh_source_fields(widget, channel, path)?;
    editable_field(key, label, &text, if value.as_bool().is_some() { None } else { Some(if value.as_f64().is_some() { InputKind::Number } else { InputKind::Text }) }, fields, None)
}

/// 📍️ A mesh vertex edits its XYZ components at their existing document paths.
fn mesh_vertex_input(key: &str, label: &str, widget: &str, channel: &str, path: &[String], values: [f64; 3]) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_s_procedural_core_semantic_ui::{ui_label, ui_text, ui_value_map};
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.mesh-vertex", "fixed UI mesh vertex admission failed");
    let mut group = semio_ui_contract::vector_input(ui_label(label)?).commit(ui_text("blur")?).try_id(key).map_err(|_| error())?;
    let mut axis_path = path.to_vec();
    axis_path.push(String::new());
    for (index, (axis, value)) in ["X", "Y", "Z"].into_iter().zip(values).enumerate() {
        axis_path[path.len()] = index.to_string();
        let args = ui_value_map(mesh_source_fields(widget, channel, &axis_path)?)?;
        let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(args))?;
        let args = args.ok_or_else(error)?;
        group = group.try_axis(&format!("{key}.{index}.field.input"), ui_label(format!("{label} {axis}"))?, value, |field| {
            field.try_on_with(Trigger::Commit, action, args).map_err(|(field, _)| field)
        }).map_err(|_| error())?;
    }
    group.try_build().map_err(|_| error())
}

/// 🎨️ Asset fields remain reachable through the same bounded tree window authority.
fn mesh_asset_input(windows: &semio_plugin::TreeWindows<'_>, key: &str, label: &str, widget: &str, channel: &str, path: &[String], asset: &semio_framework_pack_json::Value, source: &semio_framework_pack_json::Value, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_framework_pack_json::Value;
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.asset", "fixed UI asset admission failed");
    let row = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
    let fields = [("baseColor", labels.mesh_base_color.as_str(), Value::Array(vec![Value::from(1); 4])), ("metallic", labels.mesh_metallic.as_str(), Value::from(0)), ("roughness", labels.mesh_roughness.as_str(), Value::from(1)), ("emissive", labels.mesh_emissive.as_str(), Value::Array(vec![Value::from(0); 3])), ("normalScale", labels.mesh_normal_scale.as_str(), Value::Array(vec![Value::from(1); 2])), ("occlusionStrength", labels.mesh_occlusion_strength.as_str(), Value::from(1)), ("alphaCutoff", labels.mesh_alpha_cutoff.as_str(), Value::from(0.5)), ("doubleSided", labels.mesh_double_sided.as_str(), Value::from(false))];
    let roles = [("baseColorTexture", labels.mesh_base_color_texture.as_str()), ("metallicRoughnessTexture", labels.mesh_metallic_roughness_texture.as_str()), ("normalTexture", labels.mesh_normal_texture.as_str()), ("occlusionTexture", labels.mesh_occlusion_texture.as_str()), ("emissiveTexture", labels.mesh_emissive_texture.as_str())];
    let texture = path[0] == "textures";
    semio_plugin::tree_window_indexed_item(windows, row, key, true, if texture { 5 } else { 16 }, |index| {
        if index == 0 { let mut name_path = path.to_vec(); name_path.push("name".into()); return editable_field(&format!("{key}.name"), labels.mesh_asset_name.as_str(), &path[1], Some(InputKind::Text), mesh_source_fields(widget, channel, &name_path)?, None); }
        if index == 1 { return mesh_source_button(&format!("{key}.remove"), labels.input_list_remove.as_str(), widget, channel, path, "remove", None, ""); }
        if texture { return match index {
            2 => mesh_texture_button(&format!("{key}.replace"), labels.mesh_replace_texture.as_str(), widget, channel, &path[1]),
            3 => tree_item(&format!("{key}.mime"), format!("MIME: {}", asset.get("mime").and_then(Value::as_str).unwrap_or(""))),
            _ => tree_item(&format!("{key}.bytes"), format!("{}: {} B", labels.mesh_values.as_str(), asset.get("bytes").and_then(Value::as_array).map_or(0, Vec::len))),
        }; }
        if index < 10 { let (field, field_label, default) = &fields[index - 2]; let mut field_path = path.to_vec(); field_path.push((*field).into()); return mesh_source_node(windows, &format!("{key}.{field}"), field_label, widget, channel, &field_path, asset.get(field).unwrap_or(default), source, labels); }
        if index == 10 { let mut field_path = path.to_vec(); field_path.push("alphaMode".into()); return mesh_source_select(&format!("{key}.alphaMode"), labels.mesh_alpha_mode.as_str(), widget, channel, &field_path, asset.get("alphaMode").and_then(Value::as_str).unwrap_or("OPAQUE"), &[("OPAQUE".into(), labels.mesh_alpha_opaque.as_str().into()), ("MASK".into(), labels.mesh_alpha_mask.as_str().into()), ("BLEND".into(), labels.mesh_alpha_blend.as_str().into())]); }
        let (role, role_label) = roles[index - 11];
        mesh_texture_role_input(windows, &format!("{key}.{role}.fields"), role_label, widget, channel, path, role, asset, source, labels)
    })
}

/// 🧵️ A texture role exposes its bounded choices only when its retained window is expanded.
fn mesh_texture_role_input(windows: &semio_plugin::TreeWindows<'_>, key: &str, label: &str, widget: &str, channel: &str, path: &[String], role: &str, asset: &semio_framework_pack_json::Value, source: &semio_framework_pack_json::Value, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_framework_pack_json::Value;
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.texture-role", "fixed UI texture role admission failed");
    let row = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
    semio_plugin::tree_window_indexed_item(windows, row, key, false, 7, |index| {
        let mut role_path = path.to_vec(); role_path.push(role.into());
        let selected = asset.get(role).and_then(Value::as_str).unwrap_or("");
        if index == 0 {
            return texture_choice(windows, &format!("{key}.choice"), label, widget, channel, &role_path, selected, source.get("textures").and_then(Value::as_object), labels);
        }
        if index == 1 { return editable_field(&format!("{key}.name"), labels.mesh_asset_name.as_str(), selected, Some(InputKind::Text), mesh_source_fields(widget, channel, &role_path)?, None); }
        if index == 2 { let mut uv_path = path.to_vec(); uv_path.extend(["textureCoordinates".into(), role.into()]); let uv = asset.get("textureCoordinates").and_then(|value| value.get(role)).and_then(Value::as_u64).unwrap_or(0).to_string(); return editable_field(&format!("{key}.uv"), labels.mesh_uv_set.as_str(), &uv, Some(InputKind::Number), mesh_source_fields(widget, channel, &uv_path)?, None); }
        let (field, field_label, default, values) = [("wrapS", labels.mesh_wrap_s.as_str(), 10497, &[33071,33648,10497][..]), ("wrapT", labels.mesh_wrap_t.as_str(), 10497, &[33071,33648,10497][..]), ("magFilter", labels.mesh_mag_filter.as_str(), 9729, &[9728,9729][..]), ("minFilter", labels.mesh_min_filter.as_str(), 9729, &[9728,9729,9984,9985,9986,9987][..])][index - 3];
        let mut sampler_path = path.to_vec(); sampler_path.extend(["textureSamplers".into(), role.into(), field.into()]);
        let selected = asset.get("textureSamplers").and_then(|value| value.get(role)).and_then(|value| value.get(field)).and_then(Value::as_u64).unwrap_or(default).to_string();
        let options: Vec<_> = values.iter().map(|value| (value.to_string(), match value { 33071 => labels.mesh_wrap_clamp.as_str(), 33648 => labels.mesh_wrap_mirror.as_str(), 10497 => labels.mesh_wrap_repeat.as_str(), 9728 => labels.mesh_filter_nearest.as_str(), 9729 => labels.mesh_filter_linear.as_str(), 9984 => labels.mesh_filter_nearest_nearest.as_str(), 9985 => labels.mesh_filter_linear_nearest.as_str(), 9986 => labels.mesh_filter_nearest_linear.as_str(), _ => labels.mesh_filter_linear_linear.as_str() }.into())).collect();
        mesh_source_select(&format!("{key}.{field}"), field_label, widget, channel, &sampler_path, &selected, &options)
    })
}

/// 🖼️ Small libraries use a select. Large libraries expose every texture through the shared windowed tree.
fn texture_choice(windows: &semio_plugin::TreeWindows<'_>, key: &str, label: &str, widget: &str, channel: &str, path: &[String], selected: &str, textures: Option<&semio_framework_pack_json::Object>, labels: &Generation3dLabels) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut options = vec![(String::new(), labels.mesh_no_texture.as_str().to_owned())];
    if let Some(textures) = textures {
        options.extend(textures.iter().map(|(name, _)| (name.to_owned(), name.to_owned())));
    }
    if !options.iter().any(|(name, _)| name == selected) {
        options.push((selected.to_owned(), selected.to_owned()));
    }
    if options.len() <= semio_ui_contract::UI_FIXED_LIST_ITEMS {
        return mesh_source_select(key, label, widget, channel, path, selected, &options);
    }
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.texture-choice", "texture choice admission failed");
    let group = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
    semio_plugin::tree_window_indexed_item(windows, group, key, false, options.len(), |index| {
        let (value, name) = &options[index];
        let mut fields = mesh_source_fields(widget, channel, path)?;
        fields.push(("value", semio_s_procedural_core_semantic_ui::ui_value_text(value)?));
        let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(semio_s_procedural_core_semantic_ui::ui_value_map(fields)?))?;
        semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(name)?)
            .try_id(format!("{key}.{index}")).map_err(|_| error())?
            .selected(value == selected)
            .try_on_with(Trigger::Activate, action, args.ok_or_else(error)?).map_err(|_| error())?
            .try_build().map_err(|_| error())
    })
}

/// 🎛️ Canonical choices publish through the same structured mesh input command.
fn mesh_source_select(key: &str, label: &str, widget: &str, channel: &str, path: &[String], value: &str, options: &[(String, String)]) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.asset-select", "fixed UI asset select admission failed");
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(semio_s_procedural_core_semantic_ui::ui_value_map(mesh_source_fields(widget, channel, path)?)?))?;
    let mut select = semio_ui_contract::select(semio_s_procedural_core_semantic_ui::ui_text(value)?).try_id(format!("{key}.input")).and_then(|select| select.try_label(label)).map_err(|_| error())?;
    for (value, label) in options { select = select.try_item(semio_s_procedural_core_semantic_ui::ui_text(value)?, semio_s_procedural_core_semantic_ui::ui_label(label)?).map_err(|_| error())?; }
    let select = match args { Some(args) => select.try_on_with(Trigger::Change, action, args), None => select.try_on(Trigger::Change, action) }.map_err(|_| error())?.try_build().map_err(|_| error())?;
    semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?.try_child(select).map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 🔘 A source list action publishes through the same absolute text input mutation.
fn mesh_source_button(key: &str, label: &str, widget: &str, channel: &str, path: &[String], operation: &str, destination: Option<usize>, value: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.mesh-button", "fixed UI mesh button admission failed");
    let mut fields = mesh_source_fields(widget, channel, path)?;
    fields.push(("operation", semio_s_procedural_core_semantic_ui::ui_value_text(operation)?)); fields.push(("value", semio_s_procedural_core_semantic_ui::ui_value_text(value)?));
    if let Some(destination) = destination { fields.push(("destination", UiValue::Number(destination as f64))); }
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(semio_s_procedural_core_semantic_ui::ui_value_map(fields)?))?;
    let button = semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
    match args { Some(args) => button.try_on_with(Trigger::Activate, action, args), None => button.try_on(Trigger::Activate, action) }.map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 🖼️ File selection retains the exact source target in the existing import invocation.
fn mesh_texture_button(key: &str, label: &str, widget: &str, channel: &str, texture: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.texture-button", "fixed texture button admission failed");
    let fields = vec![("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("channel", semio_s_procedural_core_semantic_ui::ui_value_text(channel)?), ("textureId", semio_s_procedural_core_semantic_ui::ui_value_text(texture)?)];
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("importDocumentRequest", Some(semio_s_procedural_core_semantic_ui::ui_value_map(fields)?))?;
    let button = semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| error())?;
    match args { Some(args) => button.try_on_with(Trigger::Activate, action, args), None => button.try_on(Trigger::Activate, action) }.map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 🧬️ Structured paths are retained action arguments on the existing input command.
fn mesh_source_fields(widget: &str, channel: &str, path: &[String]) -> UiAssemblyResult<Vec<(&'static str, UiValue)>> {
    Ok(vec![("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("channel", semio_s_procedural_core_semantic_ui::ui_value_text(channel)?), ("facet", semio_s_procedural_core_semantic_ui::ui_value_text("meshSource")?), ("path", ui_value_list(path.iter().map(|part| semio_s_procedural_core_semantic_ui::ui_value_text(part)).collect::<UiAssemblyResult<Vec<_>>>()?)?)])
}

/// 📃️ Ordered typed inputs share the host's tree window and absolute command bindings.
fn collection_input(windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, key: &str, label: &str, widget: &str, channel: &str, items: &[semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue], cardinality: &semio_os_flow::neural::Cardinality, labels: &Generation3dLabels, highlighted: bool) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let error = || semio_plugin::PluginAssemblyError::new("ui.inspection.collection", "fixed UI collection admission failed");
    let target = graph_port_id(widget, channel, true);
    let hover = Some((GraphTargetKind::Handle, target.as_str()));
    let mut group = inspector_hover_row(key, label, hover)?.highlighted(highlighted);
    if items.len() < 1024 && cardinality.accepts(items.len() + 1) {
        group = group.try_child(collection_button(&format!("{key}.add"), &format!("{label}: {}", labels.input_list_add.as_str()), widget, channel, "add", items.len(), None)?).map_err(|_| error())?;
    }
    semio_plugin::tree_window_indexed_item(windows, group, key, true, items.len(), |index| {
        let item_key = format!("{key}.{index}");
        let item_label = format!("{label} {} {}", labels.input_list_item.as_str(), index + 1);
        let literal = widget_input_literal(&items[index]);
        let mut row = inspector_hover_row(&item_key, &item_label, hover)?.highlighted(highlighted);
        let schema = items[index].schema();
        if matches!(schema, "point" | "vector") {
            row = row.try_child(highlight_inspector_node(coordinate_input(&item_key, &item_label, widget, channel, None, Some(index), Some(&literal))?, highlighted)).map_err(|_| error())?;
        } else {
            let value = literal.get("value").map(|value| value.as_str().map(str::to_owned).unwrap_or_else(|| semio_framework_pack_json::to_json_string(value))).unwrap_or_default();
            let key = format!("{item_key}.value");
            let control = if schema == "text" {
                editable_text_input(windows, locale, &key, &item_label, widget, channel, Some(index), &value, true)?
            } else {
                editable_item(&key, &item_label, widget, channel, None, Some(index), &value, (schema == "number").then_some(InputKind::Number))?
            };
            row = row.try_child(control).map_err(|_| error())?;
        }
        let mut buttons = Vec::new();
        if cardinality.accepts(items.len() - 1) { buttons.push(("remove", labels.input_list_remove.as_str(), None)); }
        if index > 0 { buttons.push(("up", labels.input_list_up.as_str(), Some(index - 1))); }
        if index + 1 < items.len() { buttons.push(("down", labels.input_list_down.as_str(), Some(index + 1))); }
        for (suffix, action_label, destination) in buttons {
            row = row.try_child(collection_button(&format!("{item_key}.{suffix}"), &format!("{item_label}: {action_label}"), widget, channel, if destination.is_some() { "move" } else { "remove" }, index, destination)?).map_err(|_| error())?;
        }
        row.try_build().map_err(|_| error())
    })
}

/// 🔘 A list action publishes its exact index and destination through the retained command.
fn collection_button(key: &str, label: &str, widget: &str, channel: &str, operation: &str, index: usize, destination: Option<usize>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut fields = vec![("widgetId", semio_s_procedural_core_semantic_ui::ui_value_text(widget)?), ("channel", semio_s_procedural_core_semantic_ui::ui_value_text(channel)?), ("operation", semio_s_procedural_core_semantic_ui::ui_value_text(operation)?), ("index", UiValue::Number(index as f64)), ("value", semio_s_procedural_core_semantic_ui::ui_value_text("")?)];
    if let Some(destination) = destination { fields.push(("destination", UiValue::Number(destination as f64))); }
    let (action, args) = ActionFactory::new(GENERATION_3D_PLAY_APP_ID).action("setWidgetInput", Some(semio_s_procedural_core_semantic_ui::ui_value_map(fields)?))?;
    let button = semio_ui_contract::button(semio_s_procedural_core_semantic_ui::ui_label(label)?).try_id(key).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.list-button", "fixed UI button admission failed"))?;
    match args { Some(args) => button.try_on_with(Trigger::Activate, action, args), None => button.try_on(Trigger::Activate, action) }.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.list-binding", "fixed UI button admission failed"))?.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.inspection.list-button", "fixed UI button admission failed"))
}

//#endregion 🧪️Tests

fn ui_value_list(values: impl IntoIterator<Item = UiValue>) -> UiAssemblyResult<UiValue> {
    let mut builder = UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.value.list", "fixed UI admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.value.list.item", "fixed UI admission failed"))?;
    }
    Ok(UiValue::List(builder.finish()))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
