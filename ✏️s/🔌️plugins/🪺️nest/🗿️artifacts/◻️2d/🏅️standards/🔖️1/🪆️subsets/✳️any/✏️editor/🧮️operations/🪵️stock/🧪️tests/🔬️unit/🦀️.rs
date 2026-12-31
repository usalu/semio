//! 🧪️ Guarded stock contour copy-local pointer drafts.

use super::*;
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::{Nest2dContour, Nest2dCubicSegment, Nest2dLineSegment, Nest2dSegment};

#[test]
fn drag_preserves_captured_outline_guard_and_copy_offset() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🖼️scene/🪡️contour-handles/🧪️tests/🧫️fixtures/handles.json")).unwrap();
    let point = |name| [fixture[name][0].as_f64().unwrap(), fixture[name][1].as_f64().unwrap()];
    let contour = Nest2dContour { start: [0., 0.], segments: vec![Nest2dSegment::Line(Nest2dLineSegment { to: [20., 0.] }), Nest2dSegment::Line(Nest2dLineSegment { to: [20., 20.] }), Nest2dSegment::Line(Nest2dLineSegment { to: [0., 20.] })] };
    let stock = Nest2dStock { id: fixture["stockId"].as_str().unwrap().into(), quantity: 1, outline: Nest2dStockOutline::Contour(contour), ..Default::default() };
    let drag = StockAnchorDrag::capture(&stock, 1, point("offset"), point("origin")).unwrap();
    let event = drag.at(point("pointer")).unwrap();
    assert_eq!(event.edit.point.expected, [20., 0.]);
    assert_eq!(event.edit.point.replacement, [23., -2.]);
    assert!(event.changed(&stock).is_ok());
    let mut peer = stock.clone();
    if let Nest2dStockOutline::Contour(contour) = &mut peer.outline { contour.start[0] -= 1.; }
    assert!(event.changed(&peer).is_err());
    peer = stock.clone(); peer.cost = 7.;
    assert!(event.changed(&peer).is_ok());
    let target = drag.gesture_target();
    let witness = drag.gesture_base();
    assert_eq!(witness.len(), fixture["witnessFields"].as_u64().unwrap() as usize);
    assert_eq!(witness[0], fixture["witnessTag"].as_str().unwrap());
    let restored = StockAnchorDrag::from_gesture(&target, &witness, point("origin")).unwrap();
    assert_eq!(restored.at(point("pointer")).unwrap(), event);
    assert_eq!(restored.marker(point("pointer")), Some(point("draftMarker")));
    assert!(restored.at(point("pointer")).unwrap().changed(&peer).is_ok());
    let mut broken = witness.clone(); broken[4] = "1".into();
    assert!(StockAnchorDrag::from_gesture(&target, &broken, point("origin")).is_none());
    broken = witness.clone(); broken[1] = "not-a-shape-source".into();
    assert!(StockAnchorDrag::from_gesture(&target, &broken, point("origin")).is_none());
    broken = witness.clone(); broken[2] = "NaN".into();
    assert!(StockAnchorDrag::from_gesture(&target, &broken, point("origin")).is_none());
    assert!(StockAnchorDrag::from_gesture("stock-contour::1", &witness, point("origin")).is_none());
    broken = witness.clone(); broken[2] = "1".repeat(33);
    assert!(StockAnchorDrag::from_gesture(&target, &broken, point("origin")).is_none());
    broken = witness.clone(); broken[1].replace_range(15..16, "F");
    assert!(StockAnchorDrag::from_gesture(&target, &broken, point("origin")).is_none());
    assert!(StockAnchorDrag::from_gesture(&target, &witness[..9], point("origin")).is_none());
    assert!(StockAnchorDrag::from_gesture(&target, &witness, [f64::INFINITY, 0.]).is_none());
    assert!(drag.at([f64::NAN, 0.]).is_none());
    assert!(StockAnchorDrag::capture(&stock, 4, point("offset"), point("origin")).is_none());
}


#[test]
fn exact_local_anchor_moves_both_adjacent_cubic_controls() {
    let contour = Nest2dContour { start: [0., 0.], segments: vec![
        Nest2dSegment::Cubic(Nest2dCubicSegment { control1: [2., 0.], control2: [8., 0.], to: [10., 0.] }),
        Nest2dSegment::Cubic(Nest2dCubicSegment { control1: [10., 2.], control2: [10., 8.], to: [10., 10.] }),
        Nest2dSegment::Line(Nest2dLineSegment { to: [0., 10.] }),
    ] };
    let stock = Nest2dStock { id: "stock".into(), quantity: 1, outline: Nest2dStockOutline::Contour(contour), ..Default::default() };
    let drag = StockAnchorDrag::capture(&stock, 1, [0., 0.], [10., 0.]).unwrap();
    let restored = StockAnchorDrag::from_gesture(&drag.gesture_target(), &drag.gesture_base(), [10., 0.]).unwrap();
    let event = restored.to_local([12., 3.]).unwrap();
    assert_eq!(event.edit.point.replacement, [12., 3.]);
    assert_eq!(event.edit.incoming.unwrap().replacement, [10., 3.]);
    assert_eq!(event.edit.outgoing.unwrap().replacement, [12., 5.]);
    assert!(event.changed(&stock).is_ok());
}
