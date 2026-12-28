//! 🔤️ Typing goes on, composition included, while another author changes the drawing, and the finished text lands on it.

use super::*;

#[test]
fn a_composed_text_keeps_its_draft_and_commits_onto_the_changed_drawing() {
    let identity = |name: &str| semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    let mut text = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("typed"), "Text");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut text).id = "typed".into();
    let document = DrawingSnapshot { layers: vec![text.clone()].into(), ..Default::default() };
    let mut session = admitted_session("text", "");
    let operation = base(&document).operation.expect("an admitted operation");
    assert!(session.begin_text_edit(&document, "typed", &operation).unwrap());
    let draft = session.text_edit().expect("an open draft").id;
    for composing in ["に", "にほ"] {
        session.input_text_edit(&draft, composing).unwrap();
    }
    let other = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("other"), "Other");
    let changed = DrawingSnapshot { layers: vec![other, text].into(), ..Default::default() };
    session.input_text_edit(&draft, "日本").unwrap();
    assert_eq!(session.text_edit().expect("the draft survives").value, "日本");
    let emit = session.commit_text_edit(&changed, Some(&operation), &draft, "日本").unwrap();
    assert!(matches!(emit.artifact_mutations.as_slice(), [DrawingMutation::UpdateText(_)]), "the typed text lands on the changed drawing");
}
