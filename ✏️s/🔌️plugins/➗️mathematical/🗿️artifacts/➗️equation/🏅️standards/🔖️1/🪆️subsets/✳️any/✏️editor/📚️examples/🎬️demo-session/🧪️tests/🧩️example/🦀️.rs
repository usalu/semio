#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = include_str!("../../🖼️assets/🎮️.cmd.semio");
    assert!(text.len() > 64);
    assert!(text.starts_with("semio mathematical.equation.cmd v1\n"));
    assert!(text.contains("\nsteps=[\n"));
}
