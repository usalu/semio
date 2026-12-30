use super::*;

#[test]
fn the_viewport_declares_box_and_lasso_selection_the_three_gizmos_and_the_selection_domain() {
    let definition = definition();
    assert_eq!((definition.id.as_str(), definition.body_key.as_str(), definition.utilities.len(), definition.interactions.len()), (WINDOW_KIND_ID, BODY_KEY, 5, 1));
    assert_eq!(definition.utilities, ["selectMarquee", "selectLasso", "move", "rotate", "scale"].map(semio_plugin::UtilityRef::from).to_vec());
}
