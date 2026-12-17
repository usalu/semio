#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📄️projection-pages.rs"]
mod projection;

use projection::{ProjectionNext, ProjectionPages};

fn main() {
    let mut capture = ProjectionPages::new(1, [7; 32], 16, 4).unwrap();
    assert!(capture.ready(2, &[7; 32], 5).is_err());
    capture.ready(1, &[7; 32], 5).unwrap();
    assert!(capture.page(1, 1, 4, false).is_err());
    capture.page(1, 0, 4, false).unwrap();
    capture.page(1, 4, 1, true).unwrap();
    capture.begin_close(ProjectionNext::Acknowledge).unwrap();
    assert!(capture.cancel().is_err());
    assert!(capture.closed(2, ProjectionNext::Acknowledge).is_err());
    capture.closed(1, ProjectionNext::Acknowledge).unwrap();
    assert_eq!(capture.next(), ProjectionNext::Closed);
    let mut cancelled = ProjectionPages::new(2, [8; 32], 8, 4).unwrap();
    cancelled.cancel().unwrap();
    cancelled.begin_close(ProjectionNext::Cancel).unwrap();
    cancelled.closed(2, ProjectionNext::Cancel).unwrap();
    assert_eq!(cancelled.next(), ProjectionNext::Closed);
}
