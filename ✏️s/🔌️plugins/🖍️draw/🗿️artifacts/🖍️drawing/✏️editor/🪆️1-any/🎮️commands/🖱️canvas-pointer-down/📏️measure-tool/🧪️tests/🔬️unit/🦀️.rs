//! 🧪️ The measure tool keeps a line and writes nothing.
use super::*;

#[test]
fn a_measuring_drag_keeps_its_line_and_writes_nothing_and_the_next_press_clears_it() {
    let mut session = DrawingSession::new(MEASURE_UTILITY, "measure-seed");
    let pointer = |world| DrawingPointer { utility: MEASURE_UTILITY.into(), world, shift: false, alt: false, ctrl: true, meta: false };
    session.press(pointer([10.0, 10.0])).unwrap();
    let emit = session.release_measure([13.0, 14.0], false);
    assert!(emit.artifact_mutations.is_empty());
    assert_eq!(session.window_transient.measured, "10 10 13 14");
    assert_eq!(measured(&DrawingGesturePreview::default(), &session.window_transient.measured), Some([10.0, 10.0, 13.0, 14.0]));
    session.press(pointer([50.0, 50.0])).unwrap();
    assert!(session.window_transient.measured.is_empty());
}

#[test]
fn the_readout_names_length_angle_width_and_height() {
    assert_eq!(measure_readout("{length}/{angle}/{width}/{height}", [1.0, 1.0], [4.0, -3.0]), "5/53.13/3/4");
}
