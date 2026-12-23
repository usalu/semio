//! 🧪️ Page miniatures match the shared fixture, are drawn once per content and card samples are real drawings.

use super::*;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;

fn fixture_page() -> (LayoutSnapshot, serde_json::Value) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut doc = default_document();
    let page = &mut doc.pages[0];
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    (page.width, page.height, page.parent_page_id) = (number(&fixture["page"][0]), number(&fixture["page"][1]), None);
    let layer_id = page.frames[0].layer_id().to_string();
    page.frames = fixture["frames"].as_array().unwrap().iter().enumerate().map(|(at, row)| {
        let [x, y, width, height] = std::array::from_fn(|index| number(&row["bounds"][index]));
        let fill = std::array::from_fn(|index| number(&row["fill"][index]) as f32);
        Frame::Rect { id: format!("probe-{at}"), layer_id: layer_id.clone(), bounds: LayoutBounds { x, y, width, height, rotation: 0.0 }, locked: None, visible: None, fill: Some(fill), stroke: None }
    }).collect();
    (doc, fixture)
}

#[test]
fn page_cells_match_the_shared_fixture() {
    let (doc, fixture) = fixture_page();
    let cells = page_cells(&doc, &doc.pages[0]);
    for probe in fixture["probes"].as_array().unwrap() {
        let at = probe["cell"][1].as_u64().unwrap() as usize * SIDE + probe["cell"][0].as_u64().unwrap() as usize;
        assert_eq!(cells[at].to_vec(), probe["rgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>(), "{probe}");
    }
}

#[test]
fn a_page_is_drawn_once_until_what_it_shows_changes() {
    let (mut doc, _) = fixture_page();
    doc.pages[0].width = 161.0;
    let mut budget = 1;
    let first = page_thumbnail(&doc, &doc.pages[0], &mut budget).expect("drawn");
    assert_eq!(budget, 0);
    assert_eq!(page_thumbnail(&doc, &doc.pages[0], &mut budget).as_ref(), Some(&first), "an unchanged page costs no drawing");
    doc.pages[0].frames.pop();
    assert_eq!(page_thumbnail(&doc, &doc.pages[0], &mut budget), None, "a changed page waits for budget");
    let mut budget = 1;
    assert_ne!(page_thumbnail(&doc, &doc.pages[0], &mut budget), Some(first));
}

#[test]
fn every_catalogue_kind_has_its_own_picture() {
    let mut budget = THUMBNAILS_PER_RENDER;
    let mut pictures: Vec<String> = ["page", "rect", "text"].iter().map(|kind| kind_thumbnail(kind, &mut budget).expect("built-in picture")).collect();
    for entry in semio_s_artifact_layout_card_registry::entries() {
        pictures.push(card_thumbnail(entry.descriptor, &mut budget).expect("card picture"));
    }
    let count = pictures.len();
    pictures.sort();
    pictures.dedup();
    assert_eq!(pictures.len(), count);
}
