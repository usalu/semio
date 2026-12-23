use protocol::{ColdMutation, Mutation, MutationDiff};
use protocol::{ColdDiffAlgebra as _, ColdMutation as _, ColdMutationDiff as _};
use semio_s_artifact_layout_layout_model::validation::validate_card;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::update_card_frame::UpdateCardFrame;

fn base() -> LayoutSnapshot {
    let mut base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let bounds = LayoutBounds { x: 10.0, y: 20.0, width: 200.0, height: 120.0, rotation: 0.0 };
    base.pages[0].frames.push(Frame::Card { id: "frame-card-1".into(), layer_id: "layer-1".into(), bounds, locked: None, visible: None, card_kind: "audio-player".into(), content: "{}".into(), link_id: None });
    base.pages[0].layers.iter_mut().find(|layer| layer.id == "layer-1").expect("content layer").object_ids.push("frame-card-1".into());
    assert_eq!(semio_s_artifact_layout_layout_model::validation::validate_document(&base), Ok(()), "the base is an admissible document");
    base
}

fn update(content: Option<&str>, link_id: Option<&str>) -> LayoutMutation {
    LayoutMutation::UpdateCardFrame(UpdateCardFrame { page_id: "page-1".into(), frame_id: "frame-card-1".into(), content: content.map(Into::into), link_id: link_id.map(Into::into) })
}

fn card(snapshot: &LayoutSnapshot) -> (&str, Option<&str>) {
    let Some(Frame::Card { content, link_id, .. }) = snapshot.pages[0].frames.iter().find(|frame| frame.id() == "frame-card-1") else { panic!("card") };
    (content, link_id.as_deref())
}

fn apply(mutation: &LayoutMutation, base: &LayoutSnapshot) -> LayoutSnapshot {
    protocol::apply_diff_cold(mutation.diff(base).diff(), base).expect("card update applies")
}

#[test]
fn update_card_frame_sets_content_and_link_and_the_inverse_restores_both() {
    let base = base();
    let link = base.links[0].id.clone();
    let mutation = update(Some(r#"{"title":"Intro"}"#), Some(&link));
    let next = apply(&mutation, &base);
    assert_eq!(card(&next), (r#"{"title":"Intro"}"#, Some(link.as_str())));
    let inverse = mutation.inverse(&base).expect("inverse");
    assert_eq!(apply(&inverse[0], &next), base);
}

#[test]
fn update_card_frame_keeps_absent_fields_and_an_empty_link_unlinks() {
    let base = base();
    let link = base.links[0].id.clone();
    let linked = apply(&update(None, Some(&link)), &base);
    assert_eq!(card(&linked), ("{}", Some(link.as_str())));
    let unlinked = apply(&update(None, Some("")), &linked);
    assert_eq!(card(&unlinked), ("{}", None));
}

#[test]
fn update_card_frame_refuses_noncanonical_content_and_dangling_links() {
    let base = base();
    for refused in [update(Some(r#"{ "title": "Intro" }"#), None), update(Some(""), None), update(None, Some("link-nowhere"))] {
        assert_eq!(refused.diff(&base).diff(), &Default::default());
        assert!(refused.inverse(&base).expect("refusal inverse").is_empty());
    }
}

#[test]
fn card_kinds_are_slugs_and_content_is_canonical() {
    assert!(validate_card("audio-player-2", "{}").is_ok());
    assert!(validate_card("Audio", "{}").is_err());
    assert!(validate_card("", "{}").is_err());
    assert!(validate_card("audio-player", r#"{"b":1,"a":2}"#).is_err());
}

#[test]
fn update_card_frame_undo_and_redo_hold_for_an_unlinked_card_and_an_empty_record() {
    let empty = base();
    let link = empty.links[0].id.clone();
    let titled = apply(&update(Some(r#"{"title":"Intro"}"#), None), &empty);
    let linked = apply(&update(None, Some(&link)), &empty);
    for (before, mutation) in [(&empty, update(Some(r#"{"title":"Intro"}"#), None)), (&empty, update(None, Some(&link))), (&titled, update(Some("{}"), None)), (&linked, update(None, Some("")))] {
        let after = apply(&mutation, before);
        assert_ne!(&after, before);
        let inverse = mutation.inverse(before).expect("inverse");
        assert_eq!(&apply(&inverse[0], &after), before, "undo");
        assert_eq!(apply(&mutation, before), after, "redo");
    }
}
