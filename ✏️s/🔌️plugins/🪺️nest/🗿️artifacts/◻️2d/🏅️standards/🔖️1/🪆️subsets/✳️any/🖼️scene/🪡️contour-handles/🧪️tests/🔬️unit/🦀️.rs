//! 🧪️ Authored contour handle pages and hit parity.

use super::*;
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::{Nest2dLineSegment, Nest2dSegment};

#[test]
fn pages_reach_all_anchors_and_hit_the_drawn_coordinates() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/handles.json")).unwrap();
    let count = fixture["segments"].as_u64().unwrap() as usize;
    let contour = Nest2dContour { start: [0., 0.], segments: (1..=count).map(|i| Nest2dSegment::Line(Nest2dLineSegment { to: [i as f64, (i * 2) as f64] })).collect() };
    let offset = [fixture["offset"][0].as_f64().unwrap(), fixture["offset"][1].as_f64().unwrap()];
    assert_eq!(anchor_count(&contour), count + 1);
    let selected = fixture["selected"].as_u64().unwrap() as u32;
    let projected = page(&contour, offset, Some(selected)).unwrap();
    assert_eq!(projected.page, fixture["page"].as_u64().unwrap() as usize);
    assert_eq!(projected.pages, fixture["pages"].as_u64().unwrap() as usize);
    assert_eq!(projected.handles.len(), INTERIOR_PAGE_SIZE + 2);
    assert_eq!(projected.handles[1].anchor, fixture["expectedFirstInterior"].as_u64().unwrap() as u32);
    assert_eq!(projected.handles[INTERIOR_PAGE_SIZE].anchor, fixture["expectedLastInterior"].as_u64().unwrap() as u32);
    assert_eq!(projected.handles[0].anchor, 0);
    assert_eq!(projected.handles.last().unwrap().anchor, count as u32);
    for anchor in 0..=count as u32 {
        let page = page(&contour, offset, Some(anchor)).unwrap();
        let handle = *page.handles.iter().find(|h| h.anchor == anchor).unwrap();
        let local = anchor_point(&contour, anchor).unwrap();
        assert_eq!(handle.position, [local[0] + offset[0], local[1] + offset[1]]);
        assert_eq!(hit(&page.handles, handle.position, 0.0), Some(handle));
    }
    let id = fixture["stockId"].as_str().unwrap();
    assert_eq!(parse_target_id(&target_id(id, selected)), Some((id, selected)));
    assert!(parse_target_id("stock-contour::4").is_none());
    assert!(hit(&projected.handles, [f64::NAN, 0.], 2.).is_none());
    let mut explicit = contour.clone();
    explicit.segments.push(Nest2dSegment::Line(Nest2dLineSegment { to: explicit.start }));
    assert_eq!(anchor_count(&explicit), count + 1);
    assert_eq!(anchor_point(&explicit, (count + 1) as u32), None);
}


#[test]
fn draft_neighbors_match_authored_mixed_curve_and_closure_fixtures() {
    use semio_s_artifact_nest_2d_diff::diff::ContourAnchorEdit;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/contour-anchor.json")).unwrap();
    let offset = [100., -20.];
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case.get("after").is_some()) {
        let decode = |key| semio_framework_pack_json::from_json_str::<Nest2dContour>(&case[key].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let contour = decode("before");
        let expected = decode("after");
        let anchor = case["anchor"].as_u64().unwrap() as u32;
        let original = anchor_point(&contour, anchor).unwrap();
        let target = [original[0] + case["delta"][0].as_f64().unwrap(), original[1] + case["delta"][1].as_f64().unwrap()];
        let edit = ContourAnchorEdit::from_drag(&contour, anchor, target).unwrap();
        let paths = draft_neighbors(&contour, &edit, offset).unwrap();
        let marker = [target[0] + offset[0], target[1] + offset[1]];
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].last().copied(), Some(marker));
        assert_eq!(paths[1].first().copied(), Some(marker));
        assert!(paths.iter().all(|points| points.len() <= 258 && points.iter().flatten().all(|coordinate| coordinate.is_finite())));
        let mut committed = contour.clone();
        assert!(edit.apply(&mut committed));
        assert_eq!(committed, expected);
        let mut stale = edit.clone(); stale.point.expected[0] += 1.0;
        assert!(draft_neighbors(&contour, &stale, offset).is_none());
        assert!(draft_neighbors(&contour, &edit, [f64::NAN, 0.]).is_none());
    }
}
