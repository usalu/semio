//! 🧪️ The refusal note of a scene. See [`super`].

use super::*;
use crate::{projection::scene_builder::merge, SceneRevision};

#[test]
fn a_refusal_the_plain_pass_does_not_share_stands_first_and_speaks_for_the_scene() {
    let refused = [Violation { path: "$.entities[0].contentHash".into(), rule: "matches-content".into() }];
    let scene = noted(merge(&[], SceneRevision { document_seq: 0, report_seq: 0 }), &refused, &[]);
    let Some(Annotation::Label { id, text, tone, .. }) = scene.annotations.first() else { panic!("no note stands first") };
    assert_eq!((id.as_str(), *tone), (REFUSAL_NOTE_ID, Tone::Error));
    assert!(text.en.ends_with("the scene as a whole: our drawing rule `matches-content` is not met."), "{}", text.en);
    assert!(text.de.ends_with("die Darstellung als Ganzes: unsere Zeichenregel `matches-content` ist nicht erfüllt."), "{}", text.de);
    assert!(scene.description.en.contains(&text.en) && scene.description.de.contains(&text.de));
}
