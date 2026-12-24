//! 📊️ Windowed submission history with original field labels and explicit export actions.
use crate::editor::forms::support::{forms_action, ui_admit, ui_label, ui_value_map, ui_value_text, FORMS_PLAY_APP_ID};
use crate::editor::forms::terminology::FormsLabels;
use crate::schema::response::{FormsAnswer, FormsResponse};
use crate::FormsSnapshot;
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item_with_action;
use semio_plugin::tree_window_item;
use semio_plugin::ui_node_list;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::RowActionPlacement;
use semio_plugin::SurfaceKind;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract as ui;
use ui::{Buildable, HasBase, HasChildren};

pub const WINDOW: &str = "forms-responses";
pub const BODY: &str = "forms.play.responses";
pub const ROOT: &str = "forms-responses";
pub const RESPONSES: &str = "forms-responses.items";

pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(), label: LocalizedLabel::native("Responses", "Antworten"), body_key: BODY.into(), surface_kind: SurfaceKind::Canvas2d,
        icon_id: "list-checks".into(), options: WindowOptions::default(), actions: Vec::new(), utilities: Vec::new(),
        params_schema: None, artifact_snapshot_schema: None, input_event_schema: None, output_schema: None, capabilities: Vec::new(), interactions: Vec::new(),
    }
}

fn answer_row(answer: &FormsAnswer, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let value = match &answer.value {
        semio_framework_value::DslValue::Null => labels.unanswered.as_str().to_string(),
        semio_framework_value::DslValue::String(value) => value.clone(),
        semio_framework_value::DslValue::Bool(value) => if *value { labels.yes.as_str() } else { labels.no.as_str() }.to_string(),
        value => semio_framework_pack_json::to_json_string(value),
    };
    let item = ui_admit(ui::tree_item(ui_label(&answer.label)?).try_id(&answer.question_id))?.description(UiText::clipped(&value));
    let item = if value.len() > semio_ui_contract::UI_TEXT_MAX_BYTES {
        let mut scene = semio_plugin::TextEditorScene::base(value, None, None);
        scene.settings_json = Some(semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({ "readOnly": true, "label": answer.label })));
        ui_admit(item.default_open(true).try_child(semio_plugin::scene_surface(&format!("{}.answer", answer.question_id), ui::SurfaceKind::TextEditor, &scene, &answer.label, None)?))?
    } else { item };
    ui_admit(item.try_build())
}

fn response_row(response: &FormsResponse, labels: &FormsLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let submitted_at = i64::try_from(response.submitted_at).map(protocol::scalar::format_rfc3339_ms).unwrap_or_else(|_| response.submitted_at.to_string());
    let target = row_target(FORMS_PLAY_APP_ID, Some(ui_value_map([("id", ui_value_text(&response.id)?)])?), None)?;
    let item = ui_admit(ui::tree_item(ui_label(&response.id)?).try_id(&response.id))?
        .description(UiText::clipped(&format!("{}: {} · {}: {}", labels.answers.as_str(), response.answers.len(), labels.submitted_at.as_str(), submitted_at)))
        .target(target);
    let item = ui_admit(item.try_row_action(row_action("trash-2", labels.discard_response.as_str(), "discardResponse", RowActionPlacement::Menu)?))?;
    tree_window_item(windows, item, &response.id, true, &response.answers, |answer| answer_row(answer, labels))
}

pub fn render(spec: &FormsSnapshot, labels: &FormsLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let export = |format: &str, label: &str| tree_item_with_action(format!("{ROOT}.export-{format}"), ui_label(label)?, None,
        forms_action("exportResponses", Some(ui_value_map([("format", ui_value_text(format)?)])?))?);
    let table = |key: &str, format: &str, table: &str, label: &str| tree_item_with_action(format!("{ROOT}.export-{key}"), ui_label(label)?, None,
        forms_action("exportTable", Some(ui_value_map([("format", ui_value_text(format)?), ("table", ui_value_text(table)?)])?))?);
    let import = tree_item_with_action(format!("{ROOT}.import"), ui_label(labels.import_table.as_str())?, None, forms_action("importTableRequest", None)?);
    PanelTreeBuilder::new(ROOT)?
        .section(format!("{ROOT}.actions"), Some(ui_label(labels.actions.as_str())?), true, ui_node_list([
            export("json", labels.export_json.as_str()), export("csv", labels.export_csv.as_str()),
            table("questions-table", "csv", "definition", labels.export_questions_table.as_str()), table("responses-table", "csv", "responses", labels.export_responses_table.as_str()),
            table("spreadsheet", "xlsx", "definition", labels.export_spreadsheet.as_str()), import,
        ])?)?
        .window_section_or_placeholder(windows, RESPONSES, Some(ui_label(format!("{} ({})", labels.responses.as_str(), spec.responses.len()))?), true, &spec.responses, |response| response_row(response, labels, windows), labels.no_responses.as_str())?
        .build()
}


