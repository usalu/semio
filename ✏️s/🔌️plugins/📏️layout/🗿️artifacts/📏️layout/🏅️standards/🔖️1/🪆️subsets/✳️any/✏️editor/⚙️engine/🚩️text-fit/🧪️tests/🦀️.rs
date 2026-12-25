use super::*;

fn checked(document: &LayoutSnapshot) -> TextFit {
    for _ in 0..100_000 {
        let fit = text_fit(document);
        if !matches!(fit, TextFit::Checking { .. }) {
            return fit;
        }
    }
    panic!("the text check never finished")
}

#[test]
fn the_check_answers_again_when_the_document_changes() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert_eq!(checked(&document), TextFit::Checked(Vec::new()));
    document.stories[0].content = "word ".repeat(400);
    let TextFit::Checked(found) = checked(&document) else { panic!("the text check failed") };
    assert!(found.iter().any(|frame| frame.frame_id == "frame-text-1" && frame.page_index == 0));
    document.stories[0].content = "word".into();
    assert_eq!(checked(&document), TextFit::Checked(Vec::new()));
}

#[test]
fn a_frame_without_its_story_does_not_stop_the_check() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut lost = document.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().clone();
    let Frame::Text { id, story_id, .. } = &mut lost else { panic!("demo text frame") };
    (*id, *story_id) = ("frame-lost".into(), "story-absent".into());
    document.pages[0].frames.push(lost);
    assert!(matches!(checked(&document), TextFit::Checked(_)));
}

#[test]
fn a_frame_is_measured_with_the_line_height_of_its_own_paragraph_style() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut display = document.paragraph_styles[0].clone();
    (display.id, display.font_size, display.leading) = ("paragraph.display".into(), 34.0, 39.1);
    document.paragraph_styles.insert(0, display);
    document.stories[0].content = "word".into();
    document.stories[0].style_runs = vec![semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 4, paragraph_style_id: Some("paragraph.body".into()), character_style_id: None }];
    let Some(Frame::Text { bounds, inset, .. }) = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-text-1") else { panic!("demo text frame") };
    (bounds.height, inset.height) = (16.0, 16.0);
    assert_eq!(checked(&document), TextFit::Checked(Vec::new()));
    document.stories[0].style_runs[0].paragraph_style_id = Some("paragraph.display".into());
    let TextFit::Checked(found) = checked(&document) else { panic!("the text check failed") };
    assert_eq!(found.len(), 1);
}
