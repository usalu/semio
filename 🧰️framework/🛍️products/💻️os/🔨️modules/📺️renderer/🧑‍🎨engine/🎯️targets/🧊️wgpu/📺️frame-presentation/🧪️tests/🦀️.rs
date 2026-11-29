//! 📺️ Unit tests of frame-presentation; the work package moves the tests of its sources here.
use crate::frame_presentation::{MediaInputState, MediaInputStep};

#[test]
fn pending_media_input_holds_publication_until_release_finishes() {
    use MediaInputStep::{Collect, Hold, Release};

    let mut input = MediaInputState::default();
    assert_eq!(input.step(true, false), Release);
    assert!(input.holds_barrier(false));
    assert_eq!(input.step(false, false), Release);
    assert!(input.holds_barrier(false));
    input = MediaInputState::Released;
    assert_eq!(input.step(true, false), Hold);
    assert!(!input.holds_barrier(false));
    assert_eq!(input.step(false, false), Collect);
    assert!(input.holds_barrier(false));
    assert_eq!(input.step(true, true), Collect);
    assert!(!input.holds_barrier(true));
}
