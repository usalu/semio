//! 🧪️ Card frames on the canvas: dragging opens no job, text outlines come from the engine fonts, clips and placement
//! reach the host nodes.

use super::*;
use crate::scene::canvas_layers::{display_list_to_host_layers, CanvasChrome};
use crate::scene::layout_engine_and_views::build_interactive_display_list;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::LayoutDropPreviewState;

fn card_document(kind: &str, content: &str) -> LayoutSnapshot {
    let mut doc = default_document();
    let layer_id = doc.pages[0].layers[0].id.clone();
    doc.pages[0].frames = vec![Frame::Card { id: "card-1".into(), layer_id, bounds: LayoutBounds { x: 10.0, y: 20.0, width: 120.0, height: 80.0, rotation: 0.0 }, locked: None, visible: None, card_kind: kind.into(), content: content.into(), link_id: None }];
    doc
}

fn layers(doc: &LayoutSnapshot) -> Vec<serde_json::Value> {
    let page = &doc.pages[0];
    let list = build_interactive_display_list(doc, page, &page.id, &[], None, false, 0.0, 0.0, 1.0, None);
    assert_eq!(list.cards.len(), 1);
    display_list_to_host_layers(&list, false, CanvasChrome::default(), &LayoutDropPreviewState::default())
}

#[test]
fn moving_and_rotating_a_card_opens_no_job_and_keeps_its_geometry() {
    let mut doc = card_document("shape", "{}");
    let first = layers(&doc).pop().expect("card node");
    let opens = shared(|host| host.opens());
    for step in 1..200 {
        let Frame::Card { bounds, .. } = &mut doc.pages[0].frames[0] else { panic!("card") };
        (bounds.x, bounds.rotation) = (10.0 + f64::from(step), f64::from(step) * 0.01);
        let node = layers(&doc).pop().expect("card node");
        assert_eq!(node["segments"], first["segments"], "geometry stays card-local");
        assert_ne!(node["transform"], first["transform"]);
    }
    assert_eq!(shared(|host| host.opens()), opens);
}

#[test]
fn an_unknown_kind_paints_a_neutral_placeholder() {
    let node = layers(&card_document("nope", "{}")).pop().expect("placeholder");
    assert_eq!(node["fillRule"], "evenodd");
    assert!(node["segments"].as_array().is_some_and(|segments| !segments.is_empty()));
}

#[test]
fn card_text_is_outlined_with_the_engine_fonts() {
    let outline = services(|services| services.outline("Hi", "sans", 20.0)).expect("outline");
    assert!(outline.segments.len() > 4 && outline.advance > 5.0 && outline.ascent > 0.0);
    let points: Vec<_> = outline.segments.iter().flat_map(CardSegment::points).collect();
    assert!(points.iter().all(|[_, y]| (-30.0..=10.0).contains(y)), "y points down from the baseline");
    assert!(points.iter().any(|[_, y]| *y < -10.0));
}

#[test]
fn outline_advances_count_spaces() {
    services(|services| {
        let advance = |text: &str| services.outline(text, "sans-serif", 10.0).expect("outline").advance;
        assert!(advance(" ") > 1.0, "space {}", advance(" "));
        assert!((advance("a ") - advance("a") - advance(" ")).abs() < 0.05);
    });
}
