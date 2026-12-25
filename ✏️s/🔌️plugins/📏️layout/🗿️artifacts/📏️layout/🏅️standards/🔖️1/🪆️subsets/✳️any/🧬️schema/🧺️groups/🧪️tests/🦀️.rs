use super::*;
use crate::validation::validate_page_groups;
use crate::{LayoutBounds, Frame, FrameGroup};

fn rect(id: &str) -> Frame {
    Frame::Rect { id: id.into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0 }, locked: None, visible: None, fill: None, stroke: None }
}

fn row(id: &str, parent: Option<&str>, frames: &[&str]) -> FrameGroup {
    FrameGroup { id: id.into(), name: String::new(), parent_id: parent.map(str::to_string), frame_ids: frames.iter().map(|id| id.to_string()).collect() }
}

#[test]
fn every_admitted_change_leaves_valid_groups_of_exactly_the_quoted_bytes() {
    let frames = ["a", "b", "c", "d"].map(rect);
    let base = [row("g1", Some("g2"), &["a", "b"]), row("g2", None, &["c"])];
    let targets = ["d".to_string(), "a".to_string(), "b".to_string(), "c".to_string()];
    for change in [GroupChange::Group { id: "g3", name: "All", parent_id: None, targets: &targets }, GroupChange::Ungroup { id: "g2" }, GroupChange::Ungroup { id: "g1" }, GroupChange::Rename { id: "g1", name: "Head" }, GroupChange::Without { frame_id: "a" }, GroupChange::Set { groups: &base }] {
        assert_eq!(change.refusal(&base, &frames), None, "{change:?}");
        let built = change.built(&base, &frames);
        assert_eq!(validate_page_groups(&built, &frames), Ok(()), "{change:?}");
        assert_eq!(change.bytes(&base, &frames), copy_bytes(&built), "{change:?}");
    }
}

#[test]
fn a_click_selects_the_outermost_group_inside_the_entered_one() {
    let groups = [row("g1", Some("g2"), &["a"]), row("g2", None, &["c"])];
    assert_eq!(outer_group(&groups, "a", None), Some("g2"));
    assert_eq!(outer_group(&groups, "a", Some("g2")), Some("g1"));
    assert_eq!(outer_group(&groups, "a", Some("g1")), None);
    assert_eq!(outer_group(&groups, "c", Some("g2")), None);
    assert_eq!(outer_group(&groups, "b", None), None);
    assert_eq!(outer_group(&groups, "c", Some("g1")), None);
}
