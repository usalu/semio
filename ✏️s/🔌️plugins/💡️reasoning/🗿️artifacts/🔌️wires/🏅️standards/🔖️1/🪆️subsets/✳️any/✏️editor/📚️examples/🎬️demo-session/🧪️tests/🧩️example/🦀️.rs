#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = include_str!("../../🖼️assets/🗣️.dsl.semio");
    assert!(text.len() > 64);
    assert!(text.starts_with("semio reasoning.wires.dsl v1\n"));
    assert!(text.contains("\nfixture-root=0 meta-root=1 content=child_id="));
}
