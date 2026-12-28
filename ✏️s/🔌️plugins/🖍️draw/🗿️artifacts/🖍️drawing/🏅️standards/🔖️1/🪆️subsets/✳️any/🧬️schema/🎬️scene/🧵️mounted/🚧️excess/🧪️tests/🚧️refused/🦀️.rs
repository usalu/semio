//! 🚧️ A limit only the preparation can find is said on the canvas until a picture of the drawing is published again.
use super::*;

#[test]
fn a_failed_preparation_is_said_until_the_next_picture() {
    let mut document = DrawingSnapshot::default();
    document.id = "refused".to_string().into();
    watch(7, &document);
    failed(7, "drawing.geometry.cancelled");
    assert_eq!(scene_excess(&document), None);
    failed(7, "Painted scene cache count limit exceeded");
    assert_eq!(scene_excess(&document), Some(SceneExcess::Points));
    watch(7, &document);
    assert_eq!(scene_excess(&document), Some(SceneExcess::Points));
    shown(7);
    assert_eq!(scene_excess(&document), None);
}
