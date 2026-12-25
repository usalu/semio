use super::*;
use crate::selection_scope::{clicked_unit, entered_group, entering, whole_units};
use semio_s_artifact_layout_layout_model::Page;

fn nested() -> LayoutSnapshot {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("selection fixture");
    semio_framework_pack_json::from_json_str(&corpus["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values
}

fn page(document: &LayoutSnapshot) -> &Page {
    &document.pages[0]
}

#[test]
fn a_click_selects_the_whole_group_and_a_double_click_goes_one_level_in() {
    let document = nested();
    let all = ids(&["f-a", "f-b", "f-c"]);
    assert_eq!(sorted(clicked_unit(page(&document), "f-a", &[])), all);
    let inner = entering(page(&document), "f-a", &all).expect("enter the outer group");
    assert_eq!(sorted(inner.clone()), ids(&["f-a", "f-b"]));
    assert_eq!(entered_group(page(&document), &inner), Some("g2"));
    let frame = entering(page(&document), "f-a", &inner).expect("enter the inner group");
    assert_eq!(frame, ids(&["f-a"]));
    assert_eq!(entered_group(page(&document), &frame), Some("g1"));
    assert_eq!(entering(page(&document), "f-a", &frame), None);
    assert_eq!(clicked_unit(page(&document), "f-b", &frame), ids(&["f-b"]));
    assert_eq!(clicked_unit(page(&document), "f-d", &frame), ids(&["f-d"]));
    assert_eq!(sorted(whole_units(page(&document), &ids(&["f-c", "f-d"]), None)), ids(&["f-a", "f-b", "f-c", "f-d"]));
}

#[test]
fn leaving_selects_the_entered_group_as_a_whole() {
    let document = nested();
    let effects = leave(&document, &ids(&["f-a"])).effects;
    assert_eq!(effects, Emit::<LayoutMutation, LayoutConfigMutation>::effect(crate::layout_select_effect(&ids(&["f-a", "f-b"]), "replace")).effects);
}

#[test]
fn grouping_takes_whole_groups_and_ungrouping_dissolves_the_selected_one() {
    let document = nested();
    let arranged = group(&document, &ids(&["f-a", "f-d"]), |_| Ok("g9".to_string())).expect("group");
    assert_eq!(arranged.mutations, vec![LayoutMutation::GroupFrames(GroupFrames { page_id: "page-1".into(), id: "g9".into(), name: String::new(), parent_id: None, targets: ids(&["f-a", "f-b", "f-c", "f-d"]) })]);
    assert!(group(&document, &ids(&["f-a", "f-b", "f-c"]), |_| Ok("g9".to_string())).is_err());
    let dissolved = ungroup(&document, &ids(&["f-a", "f-b", "f-c"])).expect("ungroup");
    assert_eq!(dissolved.mutations, vec![LayoutMutation::UngroupFrames(UngroupFrames { page_id: "page-1".into(), id: "g2".into() })]);
    assert!(ungroup(&document, &ids(&["f-d"])).is_err());
}

#[test]
fn renaming_trims_and_skips_an_unchanged_name() {
    let document = nested();
    let renamed = rename(&RenamePageGroup { page_id: "page-1".into(), group_id: "g1".into(), value: " Head ".into() }, &document).expect("rename");
    assert_eq!(renamed.artifact_mutations, vec![LayoutMutation::RenameGroup(RenameGroupMutation { page_id: "page-1".into(), id: "g1".into(), name: "Head".into() })]);
    assert!(rename(&RenamePageGroup { page_id: "page-1".into(), group_id: "g1".into(), value: String::new() }, &document).expect("same").artifact_mutations.is_empty());
    assert!(rename(&RenamePageGroup { page_id: "page-1".into(), group_id: "g7".into(), value: "x".into() }, &document).is_err());
}

#[test]
fn escape_selects_the_entered_group_and_then_clears() {
    let document = nested();
    let cleared = Emit::<LayoutMutation, LayoutConfigMutation>::effect(crate::layout_clear_selection_effect()).effects;
    assert_eq!(leave(&document, &ids(&["f-a", "f-b", "f-c"])).effects, cleared);
}

#[test]
fn a_duplicate_of_an_entered_frame_joins_the_entered_group() {
    let document = nested();
    let (arranged, _) = crate::duplicate_selection::apply(&document, &ids(&["f-a"]), None, |source| Ok(format!("{source}-copy"))).expect("duplicate");
    assert!(matches!(arranged.mutations.as_slice(), [LayoutMutation::CreateFrame(_), LayoutMutation::AddGroupFrames(join)] if join.id == "g1" && join.targets == ids(&["f-a-copy"])));
}
