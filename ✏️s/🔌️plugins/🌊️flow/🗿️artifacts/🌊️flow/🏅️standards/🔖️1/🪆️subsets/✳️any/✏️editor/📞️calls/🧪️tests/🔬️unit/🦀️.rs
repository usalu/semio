//! 🧪️ Copies carry their calls: a function pasted with its caller is the one the copy calls.

use super::retarget_calls;
use crate::editor::flow::edit_rules::ContentEdit;
use semio_framework_pack_json::{self as json, Value as Json};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, FlowParam, SemioFlowSnapshot};

fn fixture() -> Json {
    json::parse(include_str!("../🧫️fixtures/🔣️.json"), json::JsonMemberPolicy::Reject).unwrap()
}

fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap()
}

fn rows<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value.get(key).and_then(Json::as_array).unwrap()
}

fn node(row: &Json) -> FlowNode {
    let params = row.get("params").and_then(Json::as_object).unwrap().iter().map(|(key, value)| FlowParam { key: key.to_string(), value: value.as_str().unwrap().to_string() }).collect();
    FlowNode { id: text(row, "id").into(), kind: text(row, "kind").into(), label: String::new(), position: Default::default(), params }
}

#[test]
fn every_rename_replaces_each_call_once() {
    for case in rows(&fixture(), "renames") {
        let mut value = text(case, "value").to_string();
        let renamed: Vec<(String, String)> = rows(case, "renamed").iter().map(|pair| pair.as_array().unwrap()).map(|pair| (pair[0].as_str().unwrap().into(), pair[1].as_str().unwrap().into())).collect();
        retarget_calls(&mut value, &renamed);
        assert_eq!(value, text(case, "expected"), "{}", text(case, "name"));
    }
}

#[test]
fn every_paste_points_its_copies_at_the_copied_functions() {
    for case in rows(&fixture(), "pastes") {
        let document = SemioFlowSnapshot { nodes: rows(case, "document").iter().map(node).collect(), ..SemioFlowSnapshot::default() };
        let copied: Vec<&str> = rows(case, "copied").iter().map(|id| id.as_str().unwrap()).collect();
        let fragment = SemioFlowSnapshot { nodes: document.nodes.iter().filter(|node| copied.contains(&node.id.as_str())).cloned().collect(), ..SemioFlowSnapshot::default() };
        let mut edit = ContentEdit::new(document);
        let added = edit.paste(&fragment, None);
        let expected = case.get("calls").and_then(Json::as_object).unwrap();
        for (old, new) in copied.iter().zip(&added) {
            let wanted = expected.iter().find(|(key, _)| key.strip_suffix("-copy") == Some(*old)).and_then(|(_, value)| value.as_str()).unwrap();
            let wanted = wanted.strip_suffix("-copy").map_or_else(|| wanted.to_string(), |function| added[copied.iter().position(|id| *id == function).unwrap()].clone());
            let held = &edit.content.nodes.iter().find(|node| node.id == *new).unwrap().params;
            assert!(held.iter().any(|param| param.value.contains(&format!("\"function\":\"{wanted}\""))), "{}: {new}", text(case, "name"));
        }
    }
}
