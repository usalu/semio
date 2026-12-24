//! 🧪️ Laws of card export: every refused card is named, and no card is drawn or flattened more often than needed.

use super::{work, *};
use crate::interchange::{export_document, export_losses, InterchangeExportAdvance, InterchangeExportSession};
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::LayoutBounds;

fn laws() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️laws.json")).unwrap()
}

fn document(cards: impl IntoIterator<Item = (String, String, String)>) -> LayoutSnapshot {
    let mut doc = default_document();
    let page = &mut doc.pages[0];
    (page.background_drawing, page.parent_page_id) = (None, None);
    page.overrides.clear();
    let layer_id = page.layers[0].id.clone();
    page.frames = cards.into_iter().enumerate().map(|(index, (id, card_kind, content))| Frame::Card { id, layer_id: layer_id.clone(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 40.0 + index as f64, height: 30.0, rotation: 0.0 }, locked: None, visible: None, card_kind, content, link_id: None }).collect();
    doc.pages.truncate(1);
    doc.background_drawing = None;
    doc
}

fn shapes() -> LayoutSnapshot {
    document((0..laws()["cards"].as_u64().unwrap()).map(|index| (format!("card-{index}"), "shape".into(), "{}".into())))
}

fn slow_vector() -> (String, String) {
    let rects: String = (0..laws()["slowVectorElements"].as_u64().unwrap()).map(|index| format!("<rect x='{}' y='{}' width='1' height='1'/>", index % 40, index / 40)).collect();
    let svg = format!("<svg xmlns='http://www.w3.org/2000/svg' width='40' height='40'>{rects}</svg>");
    ("vector".into(), serde_json::json!({ "source": svg }).to_string())
}

#[test]
fn a_refused_card_is_a_loss_carrying_its_issue_in_every_format() {
    let laws = laws();
    for case in laws["refusals"].as_array().unwrap() {
        let [kind, content, issue] = ["kind", "content", "issue"].map(|key| case[key].as_str().unwrap().to_owned());
        let doc = document([("broken".into(), kind, content), ("sound".into(), "shape".into(), "{}".into())]);
        for format in laws["formats"].as_array().unwrap().iter().map(|format| format.as_str().unwrap()) {
            let refused: Vec<_> = export_losses(&doc, format).into_iter().filter(|loss| loss.code.starts_with("layout.export.card-refused.")).map(|loss| (loss.code, loss.subject)).collect();
            assert_eq!(refused, [(format!("layout.export.card-refused.{issue}"), Some("broken".into()))], "{} {format}", case["name"]);
        }
    }
}

#[test]
fn preparing_cards_builds_one_card_record_a_turn() {
    let doc = shapes();
    work::reset();
    let (mut next, mut turns) = (0, 0);
    while !prepare_one(&doc, &mut next, &Default::default()) {
        turns += 1;
    }
    assert!(turns >= doc.pages[0].frames.len());
    assert_eq!(work::cards(), turns);
}

#[test]
fn a_step_export_flattens_each_card_once() {
    let doc = shapes();
    work::reset();
    let mut session = InterchangeExportSession::new("step").unwrap();
    while !matches!(session.advance(&doc).unwrap(), InterchangeExportAdvance::Done) {}
    assert_eq!(work::contours(), doc.pages[0].frames.len());
}

#[test]
fn a_pdf_export_checks_for_cancellation_between_the_turns_of_one_card() {
    let (kind, content) = slow_vector();
    let probe = DisplayCard::new(&document([]), "probe", &LayoutBounds { x: 0.0, y: 0.0, width: 39.0, height: 30.0, rotation: 0.0 }, &kind, &content, None);
    let turns = 1 + std::iter::repeat_with(|| advance_exact(&probe)).take_while(Option::is_none).count();
    assert!(turns > 4, "the card needs several turns: {turns}");
    let doc = document([("slow".into(), kind, content)]);
    let mut calls = 0;
    let cancelled = export_document("pdf", &doc, &mut |_| {
        calls += 1;
        calls < 4
    });
    assert_eq!(cancelled.map(|_| ()), Err("layout.interchange.cancelled".into()));
    assert_eq!(calls, 4);
    let mut seen = Vec::new();
    let finished = export_document("pdf", &doc, &mut |progress| {
        seen.push((progress.completed, progress.total));
        true
    })
    .unwrap();
    assert!(seen.len() >= turns - 4, "every remaining turn reports: {} of {turns}", seen.len());
    assert!(seen.windows(2).all(|pair| pair[0].0 * pair[1].1 <= pair[1].0 * pair[0].1), "progress never goes back: {seen:?}");
    assert_eq!(lopdf::Document::load_mem(&finished.value).unwrap().get_pages().len(), 1);
}
