use super::*;

#[test]
fn the_viewport_declares_the_three_gizmos_and_the_selection_domain() {
    let definition = definition();
    assert_eq!((definition.id.as_str(), definition.body_key.as_str(), definition.utilities.len(), definition.interactions.len()), (WINDOW_KIND_ID, BODY_KEY, 3, 1));
}
