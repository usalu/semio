//! 🧪️ Draft geometry, opening validation and properties input.

use super::*;
use semio_framework_value::FromValue;

#[test]
fn drawn_solid_preserves_exact_outline_and_opening() {
    let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_str(include_str!("🔣️.json")).unwrap();
    let ring = |name| -> Ring {
        Ring::from_value(semio_framework_pack_json::to_dsl_value(&fixture[name])).unwrap()
    };
    let mut draft = FootprintDraft::default();
    let axis = FemAxis::Y;
    let offset = 1.5;
    for [u, v] in ring("outline") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    draft.finish_ring().unwrap();
    for [u, v] in ring("outsideOpening") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    assert!(draft.finish_ring().is_err());
    assert_eq!(draft.rings().count(), 2);
    draft.open.clear();
    for [u, v] in ring("opening") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    let args = draft.finish(axis, offset).unwrap();
    assert_eq!(Ring::from_value(args.get("outline").unwrap().clone()).unwrap(), ring("outline"));
    assert_eq!(Vec::<Ring>::from_value(args.get("holes").unwrap().clone()).unwrap(), vec![ring("opening")]);
    assert_eq!(args.get("axis").unwrap().as_str(), Some("y"));
    assert_eq!(f64::from_value(args.get("baseZ").unwrap().clone()).unwrap(), offset);
}

#[test]
fn drawing_plane_is_local_to_its_window_and_frozen_while_authoring() {
    let mut window = transient::DraftWindow::default();
    window.set_plane_field("axis", "x").unwrap();
    window.set_plane_field("coordinate", "-2.5").unwrap();
    assert!(window.set_plane_field("coordinate", "NaN").is_err());
    window.draft.click(window.axis, window.coordinate, [-2.5, 1.0, 4.0]).unwrap();
    assert!(window.set_plane_field("axis", "z").is_err());
    assert!(window.draft.click(window.axis, window.coordinate, [-2.0, 1.0, 4.0]).is_err());
    assert_eq!(window.axis, FemAxis::X);
    assert_eq!(window.coordinate, -2.5);
    assert_eq!(transient::DraftWindow::default().axis, FemAxis::Z);
}
