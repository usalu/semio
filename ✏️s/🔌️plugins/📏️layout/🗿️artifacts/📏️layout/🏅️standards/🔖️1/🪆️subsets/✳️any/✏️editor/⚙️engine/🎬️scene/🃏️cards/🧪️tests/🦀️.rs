//! 🧪️ Card frames on the canvas: dragging opens no job, text outlines come from the engine fonts, clips and placement
//! reach the host nodes.

use super::*;
use crate::scene::layout_engine_and_views::build_interactive_display_list;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;

fn card_document(kind: &str, content: &str) -> LayoutSnapshot {
    let mut doc = default_document();
    let layer_id = doc.pages[0].layers[0].id.clone();
    doc.pages[0].frames = vec![Frame::Card { id: "card-1".into(), layer_id, bounds: LayoutBounds { x: 10.0, y: 20.0, width: 120.0, height: 80.0, rotation: 0.0 }, locked: None, visible: None, card_kind: kind.into(), content: content.into(), link_id: None }];
    doc
}

/// 🖼️ The nodes of `card` as the retained render work paints them once its job is done.
fn nodes_of(card: &DisplayCard) -> Vec<serde_json::Value> {
    let mut view = advance(card);
    while !view.status.done() {
        view = advance(card);
    }
    view_layers(card, &view).iter().map(|node| serde_json::from_str(node).expect("canvas node")).collect()
}

fn layers(doc: &LayoutSnapshot) -> Vec<serde_json::Value> {
    let page = &doc.pages[0];
    let list = build_interactive_display_list(doc, page, &page.id, &[], None, false, 0.0, 0.0, 1.0, None);
    assert_eq!(list.cards.len(), 1);
    nodes_of(&list.cards[0])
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

fn image_document(url: &str, cards: usize) -> LayoutSnapshot {
    let mut doc = card_document("image", "{}");
    doc.links[0].proxy_data_url = Some(url.into());
    let link = doc.links[0].id.clone();
    let mut frame = doc.pages[0].frames[0].clone();
    let Frame::Card { link_id, .. } = &mut frame else { panic!("card") };
    *link_id = Some(link);
    doc.pages[0].frames = (0..cards)
        .map(|at| {
            let mut frame = frame.clone();
            let Frame::Card { id, .. } = &mut frame else { panic!("card") };
            *id = format!("card-{at}");
            frame
        })
        .collect();
    doc
}

fn display_cards(doc: &LayoutSnapshot) -> Vec<DisplayCard> {
    let page = &doc.pages[0];
    build_interactive_display_list(doc, page, &page.id, &[], None, false, 0.0, 0.0, 1.0, None).cards
}

#[test]
fn cards_of_one_link_share_one_copy_of_its_data_across_renders() {
    let doc = image_document("data:image/png;base64,AAAA", 3);
    let cards: Vec<_> = display_cards(&doc).into_iter().chain(display_cards(&doc)).collect();
    assert_eq!(cards.len(), 6);
    let first = cards[0].asset.as_ref().expect("asset").addr();
    assert!(cards.iter().all(|card| card.asset.as_ref().is_some_and(|asset| asset.addr() == first) && card.link_index == Some(0)));
}

#[test]
fn a_damaged_data_url_is_reported_as_broken_not_as_unlinked() {
    for url in ["data:image/png;base64,%%%%", "data:image/png,plain"] {
        let card = display_cards(&image_document(url, 1)).remove(0);
        nodes_of(&card);
        let issues = shared(|host| host.findings(&card.kind, &card.content, card.asset_hash, [card.bounds[2], card.bounds[3]])).expect("findings");
        assert_eq!(issues.iter().map(|issue| issue.code).collect::<Vec<_>>(), ["card.asset-broken"], "{url}");
    }
}

#[test]
fn a_card_left_unfinished_asks_for_a_refresh_of_its_instance_once() {
    request_refresh();
    assert!(!refresh_pending(7), "a request belongs to the instance that rendered");
    assign_refresh(7);
    assign_refresh(8);
    assert!(refresh_pending(7) && !refresh_pending(8));
    assert!(take_refresh(7) && !take_refresh(7));
}
