#[test]
fn primary_asset_is_nonempty() {
    let text = include_str!("../../🖼️assets/🎮️.cmd.semio");
    assert!(text.len() > 64, "cmd session must carry real steps");
    assert!(text.starts_with("semio fem.2d.cmd v1\n"));
    assert!(text.contains("setActiveExample"));
}
