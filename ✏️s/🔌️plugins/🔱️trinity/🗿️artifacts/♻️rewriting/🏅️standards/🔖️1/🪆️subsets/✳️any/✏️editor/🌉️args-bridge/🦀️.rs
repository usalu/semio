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
        Some(DslValue::Array(items)) => items.iter().map(|item| item.as_str().map(str::to_owned).ok_or_else(|| invalid(action, format!("invalid {key} value")))).collect(),
        _ => Err(invalid(action, format!("missing {key} list"))),
    }
}

fn selection_anchor_ordinals(action: &str, args: Option<&DslValue>) -> Result<Vec<u32>, Fault> {
    match field(args, &["anchorOrdinals"]) {
        Some(DslValue::Array(items)) => items.iter().map(|item| item.as_f64().filter(|value| *value >= 0.0 && *value <= f64::from(u32::MAX) && value.fract() == 0.0).map(|value| value as u32).ok_or_else(|| invalid(action, "invalid selection anchor ordinal"))).collect(),
        _ => Err(invalid(action, "missing selection anchor ordinals")),
    }
}

fn selection_address(action: &str, args: Option<&DslValue>, keys: &[&str]) -> Result<String, Fault> {
    let Some(DslValue::Object(entries)) = args else { return Err(invalid(action, "selection arguments must be an object")); };
    let mut matched = entries.iter().filter(|(key, _)| keys.contains(&key.as_str()));
    let value = matched.next().and_then(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
        .ok_or_else(|| invalid(action, format!("missing or invalid {}", keys[0])))?;
    if matched.next().is_some() {
        return Err(invalid(action, format!("duplicate {}", keys[0])));
    }
    Ok(value.to_owned())
}

fn selection_receipt(action: &str, args: Option<&DslValue>) -> Result<Option<DslValue>, Fault> {
    let Some(value) = args.and_then(|args| args.get("selectionJson")) else { return Ok(None); };
    let Some(DslValue::Object(entries)) = args else { return Err(invalid(action, "selection arguments must be an object")); };
    if entries.iter().filter(|(key, _)| key == "selectionJson").count() > 1 {
        return Err(invalid(action, "duplicate selection receipt"));
    }
    if ["mode", "ids", "removedIds", "anchorOrdinals"].iter().any(|key| args.and_then(|args| args.get(key)).is_some()) {
        return Err(invalid(action, "selection receipt conflicts with structured fields"));
    }
    let DslValue::String(text) = value else { return Err(invalid(action, "selection receipt must be JSON text")); };
    if text.len() > super::retained_document_commands::REWRITING_BOARD_SELECTION_RAW_BYTES {
        return Err(invalid(action, "selection receipt exceeds its byte budget"));
    }
    let parsed = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|error| invalid(action, format!("invalid selection receipt: {error:?}")))?;
    let selection = semio_framework_pack_json::to_dsl_value(&parsed);
    let DslValue::Object(entries) = &selection else { return Err(invalid(action, "selection receipt must be an object")); };
    let allowed: &[&str] = match selection.get("mode") {
        Some(DslValue::String(mode)) if mode == "replace" => &["mode", "ids"],
        Some(DslValue::String(mode)) if mode == "delta" => &["mode", "ids", "removedIds", "anchorOrdinals"],
        _ => return Err(invalid(action, "unknown selection mode")),
    };
    if entries.iter().any(|(key, _)| !allowed.contains(&key.as_str())) {
        return Err(invalid(action, "unknown selection receipt field"));
    }
    Ok(Some(selection))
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
        "deleteRuleSelection" => {
            let Some(DslValue::Object(entries)) = args else { return Err(invalid(action, "selection arguments must be an object")); };
            let keys = ["surfaceId", "windowId", "revision", "windowGeneration", "documentGeneration", "nodes", "edges"];
            if entries.len() != keys.len() || keys.iter().any(|key| entries.iter().filter(|(name, _)| name.as_str() == *key).count() != 1) {
                return Err(invalid(action, "unknown, duplicate or missing rule selection field"));
            }
            Command::DeleteRuleSelection {
                surface_id: selection_address(action, args, &["surfaceId"])? ,
                window_id: selection_address(action, args, &["windowId"])? ,
                revision: selection_address(action, args, &["revision"])? ,
                window_generation: selection_address(action, args, &["windowGeneration"])? ,
                document_generation: selection_address(action, args, &["documentGeneration"])? ,
                nodes: exact_selection_chunks(action, args, "nodes")?,
                edges: exact_selection_chunks(action, args, "edges")?,
            }
        }
        "applyBoardSelection" => {
            let receipt = selection_receipt(action, args)?;
            let selection_args = receipt.as_ref().or(args);
            let merge = match required(action, selection_args, &["mode"])?.as_str() {
                "replace" => false,
                "delta" => true,
                _ => return Err(invalid(action, "unknown selection mode")),
            };
            Command::ApplyBoardSelection {
                surface_id: selection_address(action, args, SURFACE)?,
                window_id: selection_address(action, args, &["windowId", "window_id"])?,
                merge,
                ids: exact_selection_chunks(action, selection_args, "ids")?,
                removed_ids: if merge { exact_selection_chunks(action, selection_args, "removedIds")? } else { Vec::new() },
                anchor_ordinals: if merge { selection_anchor_ordinals(action, selection_args)? } else { Vec::new() },
            }
        },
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
    #[test]
    fn retained_selection_receipt_corpus_and_exclusive_encoding() {
        let fixture = semio_framework_pack_json::parse(include_str!("board-selection.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture.get("cases").unwrap().as_array().unwrap() {
            let name = case.get("name").unwrap().as_str().unwrap();
            let receipt = case.get("json").unwrap().as_str().unwrap();
            let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
                "surfaceId": "trinity.rewriting.lhs", "windowId": "window-1", "selectionJson": receipt,
            }));
            assert_eq!(command_from_action("applyBoardSelection", Some(&args)).is_ok(), case.get("valid").unwrap().as_bool().unwrap(), "{name}");
        }
        let mixed = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "trinity.rewriting.lhs", "windowId": "window-1",
            "selectionJson": "{\"mode\":\"replace\",\"ids\":[]}", "mode": "replace", "ids": []
        }));
        assert!(command_from_action("applyBoardSelection", Some(&mixed)).is_err());
        for key in ["mode", "ids", "removedIds", "anchorOrdinals"] {
            let args = DslValue::Object(vec![
                ("surfaceId".into(), DslValue::String("trinity.rewriting.lhs".into())),
                ("selectionJson".into(), DslValue::String("{\"mode\":\"replace\",\"ids\":[]}".into())),
                (key.into(), DslValue::Null),
            ]);
            assert!(command_from_action("applyBoardSelection", Some(&args)).is_err(), "{key}");
        }
        for (first, second) in [("selectionJson", "selectionJson"), ("surfaceId", "surface_id"), ("windowId", "window_id")] {
            let args = DslValue::Object(vec![
                ("selectionJson".into(), DslValue::String("{\"mode\":\"replace\",\"ids\":[]}".into())),
                (first.into(), DslValue::String("first".into())), (second.into(), DslValue::String("second".into())),
            ]);
            assert!(command_from_action("applyBoardSelection", Some(&args)).is_err(), "{first}");
        }
        let ids: Vec<String> = (0..900).map(|index| format!("bulk-parallel-edge-{index:03}")).collect();
        let receipt = semio_framework_pack_json::to_string(&semio_framework_pack_json::json!({ "mode": "replace", "ids": ids.clone() }));
        assert!(receipt.len() > 16 * 1024);
        let args = DslValue::Object(vec![
            ("surfaceId".into(), DslValue::String("trinity.rewriting.before".into())),
            ("windowId".into(), DslValue::String("before-window".into())),
            ("selectionJson".into(), DslValue::String(receipt)),
        ]);
        assert_eq!(command_from_action("applyBoardSelection", Some(&args)).unwrap(), TrinityRewritingCommand::ApplyBoardSelection {
            surface_id: "trinity.rewriting.before".into(), window_id: "before-window".into(), merge: false,
            ids, removed_ids: vec![], anchor_ordinals: vec![],
        });
        let delta = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "trinity.rewriting.lhs", "windowId": "window-1",
            "selectionJson": "{\"mode\":\"delta\",\"ids\":[],\"removedIds\":[\"a\"],\"anchorOrdinals\":[]}"
        }));
        assert_eq!(command_from_action("applyBoardSelection", Some(&delta)).unwrap(), TrinityRewritingCommand::ApplyBoardSelection {
            surface_id: "trinity.rewriting.lhs".into(), window_id: "window-1".into(), merge: true,
            ids: vec![], removed_ids: vec!["a".into()], anchor_ordinals: vec![],
        });
        let direct = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "trinity.rewriting.lhs", "windowId": "window-1",
            "mode": "delta", "ids": [], "removedIds": ["a"], "anchorOrdinals": []
        }));
        assert_eq!(command_from_action("applyBoardSelection", Some(&direct)).unwrap(), command_from_action("applyBoardSelection", Some(&delta)).unwrap());
        let large = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "trinity.rewriting.lhs", "selectionJson": "x".repeat(512 * 1024 + 1)
        }));
        assert!(command_from_action("applyBoardSelection", Some(&large)).is_err());
    }


    #[test]
    fn compact_rule_delete_requires_one_exact_field_for_each_authority() {
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({
            "surfaceId": "lhs", "windowId": "window", "revision": "root",
            "windowGeneration": "18446744073709551615", "documentGeneration": "4",
            "nodes": ["AQE"], "edges": ["AAI"]
        }));
        let command = command_from_action("deleteRuleSelection", Some(&args)).unwrap();
        assert_eq!(command.board_selection_window(), Some(("lhs", Some("window"))));
        let TrinityRewritingCommand::DeleteRuleSelection { window_generation, nodes, edges, .. } = command else { panic!("compact rule delete"); };
        assert_eq!(window_generation, "18446744073709551615");
        assert_eq!(nodes, ["AQE"]);
        assert_eq!(edges, ["AAI"]);
        let DslValue::Object(entries) = args else { panic!("object"); };
        let mut duplicate = entries.clone();
        duplicate.push(("windowId".into(), DslValue::String("other".into())));
        assert!(command_from_action("deleteRuleSelection", Some(&DslValue::Object(duplicate))).is_err());
        let mut unknown = entries;
        unknown.push(("other".into(), DslValue::Null));
        assert!(command_from_action("deleteRuleSelection", Some(&DslValue::Object(unknown))).is_err());
    }

    #[test]
    fn structured_selection_requires_one_exact_surface_and_window() {
        let cases = semio_framework_pack_json::parse(include_str!("structured-selection-address.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for row in cases.as_array().unwrap() {
            for receipt in [false, true] {
                let mut entries: Vec<_> = row.get("fields").unwrap().as_array().unwrap().iter().map(|field| {
                    let pair = field.as_array().unwrap();
                    (pair[0].as_str().unwrap().to_owned(), semio_framework_pack_json::to_dsl_value(&pair[1]))
                }).collect();
                if receipt {
                    entries.push(("selectionJson".into(), DslValue::String(r#"{"mode":"replace","ids":[]}"#.into())));
                } else {
                    entries.push(("mode".into(), DslValue::String("replace".into())));
                    entries.push(("ids".into(), DslValue::Array(vec![])));
                }
                let result = command_from_action("applyBoardSelection", Some(&DslValue::Object(entries)));
                if let Some(expected) = row.get("expected").unwrap().as_array() {
                    let TrinityRewritingCommand::ApplyBoardSelection { surface_id, window_id, .. } = result.unwrap() else { panic!("structured Board action"); };
                    assert_eq!([surface_id.as_str(), window_id.as_str()], [expected[0].as_str().unwrap(), expected[1].as_str().unwrap()]);
                } else {
                    assert!(result.is_err());
                }
            }
        }
    }
}
