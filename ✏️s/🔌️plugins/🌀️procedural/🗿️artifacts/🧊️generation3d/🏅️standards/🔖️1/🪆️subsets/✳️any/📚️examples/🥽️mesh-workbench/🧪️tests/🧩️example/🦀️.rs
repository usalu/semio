#[test]
fn primary_asset_is_nonempty() {
    let text = include_str!("../../🖼️assets/🥽️mesh-workbench/🗣️.dsl.semio");
    assert!(text.len() > 8);
}
