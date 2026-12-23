//! 🫧️ Unit tests of shell-surfaces; the work package moves the tests of its sources here.

use super::*;

#[test]
fn chrome_is_recorded_local_to_a_graph_and_clipped_to_it() {
    let graph = Rect::new(100.0, 50.0, 400.0, 300.0);
    let local = super::staged_surfaces__navbar_footer_and_overlays::surface_obscured_rect;
    assert_eq!(local(graph, Rect::new(120.0, 60.0, 80.0, 24.0)), Some([20.0, 10.0, 100.0, 34.0]));
    assert_eq!(local(graph, Rect::new(0.0, 0.0, 160.0, 500.0)), Some([0.0, 0.0, 60.0, 300.0]));
    assert_eq!(local(graph, Rect::new(500.0, 50.0, 40.0, 40.0)), None);
}
