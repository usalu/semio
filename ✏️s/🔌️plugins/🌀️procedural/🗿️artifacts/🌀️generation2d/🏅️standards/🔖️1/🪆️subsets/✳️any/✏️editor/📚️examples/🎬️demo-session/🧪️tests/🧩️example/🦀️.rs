use semio_framework_test_fixtures::fixture_text;

#[test]
fn primary_asset_is_nonempty() {
    let text = fixture_text!("../../📚️examples/🎬️demo-session/🖼️assets/🎮️.cmd.semio");
    assert!(text.len() > 64, "cmd session must carry real steps");
    assert!(text.starts_with("semio generation.2d.cmd v1\n"));
    assert!(text.contains("setActiveExample"));
}
