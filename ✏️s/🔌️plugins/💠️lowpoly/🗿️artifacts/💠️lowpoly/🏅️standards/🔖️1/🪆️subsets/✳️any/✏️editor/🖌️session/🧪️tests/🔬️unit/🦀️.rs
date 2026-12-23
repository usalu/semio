use super::*;
use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot;

fn stroke_gesture(object_id: &str, u: f32) -> LowpolyPaintGesture {
    LowpolyPaintGesture {
        states: vec!["streaming".into()],
        authoring_seed: "seed".into(),
        base_revision: "00".into(),
        transaction: protocol::TransactionRef { id: "tx-0000000000000001".into(), tool: "s.lowpoly.lowpoly@1/*#editor#paint".into() },
        leaf: LowpolyPaintGesture::leaf_value(&LowpolyMutation::ApplyPaintStroke(semio_s_artifact_lowpoly_lowpoly_mut_paint::apply_paint_stroke::ApplyPaintStroke { layer_id: None, object_id: object_id.into(), layer_index: 0, eraser: false, color: [200.0 / 255.0, 30.0 / 255.0, 30.0 / 255.0], radius: 4.0, hardness: 1.0, opacity: 1.0, spacing: 0.1, square: false, surface: false, points: vec![[u, 0.5]] })),
    }
}

/// 🫧️ The transient's pack and its scratch rehydration are exact: an open paint gesture survives both, and a
/// republished transient never drops it.
#[test]
fn transient_pack_and_scratch_round_trip_exactly() {
    let transient = LowpolyTransient::default().with_paint("lowpoly-main", Some(stroke_gesture("obj-1", 0.5)));
    let pack = transient.encode_pack();
    assert_eq!(LowpolyTransient::decode_pack(&pack).expect("transient pack"), transient);
    let scratch = LowpolyScratch::from_transient(&transient, LowpolySelection::default());
    assert_eq!(scratch.transient_snapshot(), transient, "the scratch republishes the gesture it rehydrated");
}

/// 🪟️ Paint gestures are keyed by their owning window: clearing one leaves the other.
#[test]
fn paint_gestures_are_keyed_by_window() {
    let transient = LowpolyTransient::default();
    let both = transient.with_paint("lowpoly-main", Some(stroke_gesture("obj-1", 0.25))).with_paint("lowpoly-uv", Some(stroke_gesture("obj-1", 0.75)));
    let uv_only = both.with_paint("lowpoly-main", None);
    assert!(uv_only.paint("lowpoly-main").is_none());
    assert_eq!(uv_only.paint("lowpoly-uv"), both.paint("lowpoly-uv"));
}

/// 📏️ A publication carries the open gestures alone, so its size follows the stroke and never the document's meshes.
#[test]
fn transient_size_is_independent_of_the_document() {
    let transient = LowpolyTransient::default().with_paint("lowpoly-main", Some(stroke_gesture("obj-1", 0.5)));
    assert!(transient.encode_pack().len() < 1024, "{} bytes", transient.encode_pack().len());
}

/// 👁️ The preview applies every window's provisional leaf to a copy of the painted object's layers and is empty without
/// an open gesture.
#[test]
fn paint_preview_applies_every_open_leaf() {
    let document = default_snapshot();
    assert!(LowpolyTransient::default().paint_preview_objects(&document).is_empty(), "nothing open, nothing to preview");
    let previews = LowpolyTransient::default().with_paint("lowpoly-main", Some(stroke_gesture("obj-1", 0.5))).paint_preview_objects(&document);
    assert_eq!(previews.len(), 1);
    assert_ne!(previews[0].paint_layers[0].materialized_pixels(256).expect("canonical paint layer"), document.objects[0].paint_layers[0].materialized_pixels(256).expect("canonical paint layer"), "the provisional dab shows");
    assert!(previews[0].mesh_state.is_none(), "a paint preview never copies the mesh");
}
