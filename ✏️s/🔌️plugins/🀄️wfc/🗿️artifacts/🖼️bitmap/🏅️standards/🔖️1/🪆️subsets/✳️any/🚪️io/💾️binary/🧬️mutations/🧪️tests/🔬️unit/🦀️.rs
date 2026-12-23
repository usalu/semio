//! 🧪️ Mutation binary facet — the op wire codec round-trips every variant and every kind carries a
//! distinct tag.

use crate::standards::v1::subsets::any::io::binary::mutations::*;
use crate::mutations::{pin_solution, restore_pins, add_palette_color, change_model, change_palette_color, change_seed, change_solver, paint_input_stroke, pin_pixel, remove_palette_color, resize_input, resize_output, set_input_pixels, unpin_pixel, BitmapStrokePoint};
use crate::schema::snapshot::{BitmapColor, BitmapPinnedPixel, BitmapRestart, BitmapSolver};

fn every_variant() -> Vec<BitmapMutation> {
    vec![
        change_seed(1),
        resize_input(2, 2),
        set_input_pixels(0, 0, 1, 1, ([1]).to_vec()),
        add_palette_color(2, BitmapColor::opaque(1, 1, 1)),
        change_palette_color(0, BitmapColor::opaque(2, 2, 2)),
        remove_palette_color(1),
        resize_output(2, 2, true),
        change_model(3, 2, false, Some(1)),
        pin_pixel(0, 0, 0),
        unpin_pixel(0, 0),
        paint_input_stroke(vec![BitmapStrokePoint { x: 0, y: 0 }, BitmapStrokePoint { x: 1, y: 0 }], 1),
        pin_solution(vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }]),
        restore_pins(crate::mutations::restore_pins::RestorePins::of(&[(1, 0, Some(0))]).expect("one pin")),
        change_solver(BitmapSolver { heuristic: crate::schema::snapshot::BitmapHeuristic::Mrv, max_backtracks: Some(50), restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(4), factor: Some(1.5) }, max_attempts: 3 }),
    ]
}

#[test]
fn every_variant_round_trips_the_binary_op() {
    let mut mutations = every_variant();
    mutations.push(set_input_pixels(0, 0, 5, 1, vec![1, 2, 3, 4, 5]));
    for mutation in &mutations {
        let bytes = encode_op(mutation).expect("op encodes");
        assert!(!bytes.is_empty());
        assert_eq!(&decode_op(&bytes).expect("op decodes"), mutation);
    }
    dsl::original_receiving::check_receiving_round_trip(&mutations).expect("original Bitmap receiving matches the binary codec");
}

#[test]
fn no_two_kinds_share_a_wire_encoding() {
    let encoded: Vec<Vec<u8>> = every_variant().iter().map(|mutation| encode_op(mutation).expect("op encodes")).collect();
    for (left, first) in encoded.iter().enumerate() {
        for (right, second) in encoded.iter().enumerate().skip(left + 1) {
            assert_ne!(first, second, "kinds {left} and {right} share a wire encoding, so one of them decodes as the other");
        }
    }
}

#[test]
fn a_truncated_wire_op_is_refused_rather_than_misread() {
    let bytes = encode_op(&pin_pixel(1, 2, 0)).expect("op encodes");
    assert!(decode_op(&bytes[..bytes.len() / 2]).is_err(), "half an op is not an op");
    assert!(decode_op(&[]).is_err(), "an empty buffer is not an op");
}

#[test]
fn the_normative_protocol_names_this_facets_dialect() {
    assert!(COMPONENT_PROTOCOL_SEMIO.contains("protocol wfcbitmap.mutations"));
    assert!(COMPONENT_PROTOCOL_PATH.ends_with("📡️.protocol.semio"));
}
