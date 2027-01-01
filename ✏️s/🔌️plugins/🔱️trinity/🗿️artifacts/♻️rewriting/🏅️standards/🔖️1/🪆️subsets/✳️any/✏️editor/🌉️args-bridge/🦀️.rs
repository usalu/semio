//! 🌉️ Rewriting action bridge: folds the shell `{action, args}` vocabulary (camelCase keys, JSON floats, control values, the node-graph host operations array) into the typed `TrinityRewritingCommand`.

//#region 🔖️ActionBridge
use crate::editor::rewriting::ids::elements_of_targets;
use super::TrinityRewritingCommand;
use semio_os_kernel::Viewport2d;
use semio_plugin::{DslValue, Fault, FaultCode, FaultOrigin};

fn invalid(action: &str, detail: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), format!("rewriting action '{action}' arguments do not decode: {detail}"))
}

fn field<'a>(args: Option<&'a DslValue>, keys: &[&str]) -> Option<&'a DslValue> {
    keys.iter().find_map(|key| args.and_then(|args| args.get(key))).filter(|value| !matches!(value, DslValue::Null))
}

/// 📝️ Prints a host control value into the `String` field a verb carries (`"512"`, `"true"`, or the text itself).
fn text(args: Option<&DslValue>, keys: &[&str]) -> Option<String> {
    field(args, keys).map(|value| match value {
        DslValue::String(text) => text.clone(),
        DslValue::Number(number) => {
            let float = number.as_f64();
            if float.is_finite() && float.fract() == 0.0 { format!("{}", float as i64) } else { format!("{float}") }
        }
        DslValue::Bool(flag) => flag.to_string(),
        other => semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(other)),
    })
}

fn required(action: &str, args: Option<&DslValue>, keys: &[&str]) -> Result<String, Fault> {
    text(args, keys).ok_or_else(|| invalid(action, format!("missing {}", keys[0])))
}

/// 🔡️ Ids arrive as a list, a JSON-array string, or a text field listing ids separated by commas or whitespace. An empty
/// field means the current selection.
fn ids(args: Option<&DslValue>) -> Vec<String> {
    let targets: Vec<String> = match field(args, &["ids", "nodeIds", "node_ids"]) {
        Some(DslValue::Array(items)) => items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect(),
        Some(DslValue::String(text)) if text.trim_start().starts_with('[') => semio_framework_pack_json::from_json_str::<Vec<String>>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default(),
        Some(DslValue::String(text)) => text.split(|character: char| character == ',' || character.is_whitespace()).filter(|id| !id.is_empty()).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    elements_of_targets(&targets)
}

fn exact_selection_chunks(action: &str, args: Option<&DslValue>, key: &str) -> Result<Vec<String>, Fault> {
    match field(args, &[key]) {
        Some(DslValue::Array(items)) => items.iter().map(|item| item.as_str().map(str::to_owned).ok_or_else(|| invalid(action, format!("invalid {key} chunk")))).collect(),
        _ => Err(invalid(action, format!("missing {key} chunks"))),
    }
}

/// 📷️ The board host nests its camera pose under `camera`.
fn viewport(action: &str, args: Option<&DslValue>) -> Result<Viewport2d, Fault> {
    let coordinate = |value: Option<&DslValue>, fallback: f64| value.and_then(DslValue::as_f64).unwrap_or(fallback);
    let pose = field(args, &["camera"]).ok_or_else(|| invalid(action, "missing viewport"))?;
    let viewport = Viewport2d { x: coordinate(pose.get("x"), 0.0), y: coordinate(pose.get("y"), 0.0), zoom: coordinate(pose.get("zoom"), 1.0) };
    viewport.validate().map_err(|error| invalid(action, format!("{error:?}")))?;
    Ok(viewport)
}

pub fn command_from_action(action: &str, args: Option<&DslValue>) -> Result<TrinityRewritingCommand, Fault> {
    use TrinityRewritingCommand as Command;
    const SURFACE: &[&str] = &["surfaceId", "surface_id"];
    let word = |key: &str| text(args, &[key]).unwrap_or_default();
    let need = |key: &str| required(action, args, &[key]);
    Ok(match action {
        "deleteWorkingSelection" => Command::DeleteWorkingSelection { revision: required(action, args, &["revision"])?, nodes: exact_selection_chunks(action, args, "nodes")?, edges: exact_selection_chunks(action, args, "edges")? },
        "applyBoardEvents" => Command::ApplyBoardEvents { surface_id: text(args, SURFACE).unwrap_or_default(), events_json: required(action, args, &["eventsJson"])?, window_id: text(args, &["windowId", "window_id"]) },
        "setCamera" => Command::SetViewport { surface_id: text(args, SURFACE), viewport: viewport(action, args)? },
        "setLodMode" => Command::SetLodMode { value: required(action, args, &["value", "mode"])? },
        "resetRule" => Command::ResetRule,
        "setActiveExample" => Command::SetActiveExample { example_id: required(action, args, &["exampleId", "example_id", "value", "id"])? },
        "reorganize" => Command::Reorganize,
        "patchNodes" => Command::PatchNodes { node_ids: ids(args), field: text(args, &["field"]).unwrap_or_else(|| "name".into()), value: need("value")? },
        "addNode" => {
            let coordinate = |key: &str| field(args, &[key]).and_then(DslValue::as_f64).filter(|value| value.is_finite()).ok_or_else(|| invalid(action, format!("invalid {key}")));
            Command::AddBoardNode { surface_id: required(action, args, SURFACE)?, kind: need("kind")?, x: coordinate("x")?, y: coordinate("y")? }
        }
        "addWorkingNode" => {
            let coordinate = |key: &str| field(args, &[key]).and_then(DslValue::as_f64).ok_or_else(|| invalid(action, format!("missing numeric {key}")));
            Command::AddWorkingNode { kind: text(args, &["kind"]), name: text(args, &["name"]), x: coordinate("x")?, y: coordinate("y")? }
        }
        "addRuleNode" => Command::AddRuleNode { kind: word("kind"), side: word("side") },
        "addConnectedNode" => Command::AddConnected { kind: word("kind"), side: word("side"), ids: ids(args) },
        "connectSelected" => Command::ConnectSelected { side: word("side"), ids: ids(args) },
        "setRole" => Command::SetRole { role: required(action, args, &["role", "value"])?, ids: ids(args) },
        "deleteRuleElements" => Command::DeleteElements { side: word("side"), ids: ids(args) },
        "renameVariable" => Command::RenameVariable { var: word("var"), name: required(action, args, &["name", "value"])? },
        "changeKind" => Command::ChangeKind { kind: text(args, &["kind", "value"]).unwrap_or_default(), ids: ids(args), after: text(args, &["after"]).as_deref() == Some("true") },
        "toggleDirected" => Command::ToggleDirected { var: word("var") },
        "toggleEnsure" => Command::ToggleEnsure { var: word("var") },
        "addPort" => Command::AddPort { var: word("var"), name: required(action, args, &["name", "value"])?, direction: text(args, &["direction"]).unwrap_or_else(|| "in".into()) },
        "removePort" => Command::RemovePort { var: word("var"), port: need("port")? },
        "setPort" => Command::SetPort { var: word("var"), port: need("port")?, field: need("field")?, value: word("value") },
        "setAssignment" => Command::SetAssignment { var: word("var"), value: need("value")? },
        "removeAssignment" => Command::RemoveAssignment { var: word("var"), property: need("property")? },
        "editExpression" => Command::EditExpression { var: word("var"), property: word("property"), group: text(args, &["group"]) },
        "textEdit" => Command::TextEdit { text: text(args, &["text", "value"]).unwrap_or_default() },
        "textSelect" => {
            let offset = |key: &str| text(args, &[key]).and_then(|value| value.parse().ok()).ok_or_else(|| invalid(action, format!("missing {key}")));
            Command::TextSelect { start: offset("start")?, end: offset("end")? }
        }
        "submit" => Command::CommitExpression,
        "revertExpression" => Command::RevertExpression,
        "setCondition" => Command::SetCondition { group: text(args, &["group"]), value: word("value") },
        "setStrategy" => Command::SetStrategy { field: need("field")?, value: required(action, args, &["choice", "value"])? },
        "setParameter" => Command::SetParameter { name: need("name")?, value: text(args, &["value", "pressed"]).unwrap_or_default(), commit: text(args, &["commit"]).as_deref() != Some("false") },
        "addParameter" => Command::AddParameter { name: required(action, args, &["name", "value"])?, kind: word("kind") },
        "removeParameter" => Command::RemoveParameter { name: need("name")? },
        "ruleFromSelection" => Command::RuleFromSelection { ids: ids(args) },
        "selectMatch" => Command::SelectMatch { to: required(action, args, &["to", "value"])? },
        "scrubStep" => Command::ScrubStep { to: required(action, args, &["to", "value"])? },
        "cancelPreview" => Command::CancelPreview,
        "restartPreview" => Command::RestartPreview,
        "applyRewrite" => Command::ApplyRewrite { confirmed: field(args, &["confirmed"]).is_some_and(|value| matches!(value, DslValue::Bool(true)) || value.as_str() == Some("true")) },
        "exportGraph" => Command::ExportGraph { format: text(args, &["format", "value"]).unwrap_or_else(|| "json".into()) },
        "importGraphRequest" => Command::ImportGraphRequest,
        "importGraph" => Command::ImportGraph { name: text(args, &["name", "filename"]).unwrap_or_default(), payload: required(action, args, &["payload", "contents"])? },
        _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("the trinity rewriting editor has no command for action '{action}'"))),
    })
}
//#endregion 🔖️ActionBridge

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_action_retains_the_exact_window_id() {
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "trinity.rewriting.lhs",
            "windowId": "rule-window-1",
            "eventsJson": "[]"
        }));
        let command = command_from_action("applyBoardEvents", Some(&args)).unwrap();
        assert_eq!(command, TrinityRewritingCommand::ApplyBoardEvents {
            surface_id: "trinity.rewriting.lhs".into(),
            events_json: "[]".into(),
            window_id: Some("rule-window-1".into()),
        });
    }
}
