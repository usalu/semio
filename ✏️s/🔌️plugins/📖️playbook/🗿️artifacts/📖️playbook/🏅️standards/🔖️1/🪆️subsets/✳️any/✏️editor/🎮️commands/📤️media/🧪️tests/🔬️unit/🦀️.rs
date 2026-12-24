use super::*;
use crate::flow_content_snapshot_from_steps;
use crate::standards::v1::subsets::any::io::exchange::playbook_from_document;

const FIXTURE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🔁️exchange/🔣️.json");

fn steps() -> Vec<PlaybookStep> {
    semio_framework_pack_json::from_json_str::<crate::PlaybookSpec>(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture").steps
}

#[test]
fn equal_steps_need_no_leaf() {
    assert!(replace_step_leaves(&flow_content_snapshot_from_steps(&steps()), &steps()).is_empty());
}

#[test]
fn leaves_replace_every_step_node_and_edge() {
    let before = flow_content_snapshot_from_steps(&steps());
    let mut after = steps();
    after.reverse();
    let leaves = replace_step_leaves(&before, &after);
    let count = |matches: fn(&SemioFlowMutation) -> bool| leaves.iter().filter(|leaf| matches(leaf)).count();
    assert_eq!(count(|leaf| matches!(leaf, SemioFlowMutation::RemoveEdge(_))), 2);
    assert_eq!(count(|leaf| matches!(leaf, SemioFlowMutation::RemoveNode(_))), 3);
    assert_eq!(count(|leaf| matches!(leaf, SemioFlowMutation::InsertNode(_))), 3);
    assert_eq!(count(|leaf| matches!(leaf, SemioFlowMutation::InsertEdge(_))), 2);
}

#[test]
fn a_data_url_is_decoded_and_plain_text_passes() {
    assert_eq!(opened_file_bytes("data:text/plain;base64,aGk=").expect("data url"), b"hi");
    assert_eq!(opened_file_bytes("# Plan").expect("text"), b"# Plan");
    assert!(opened_file_bytes("data:broken").is_err());
}

#[test]
fn an_empty_document_holds_no_step() {
    assert!(playbook_from_document(&Default::default()).0.steps.is_empty());
}
