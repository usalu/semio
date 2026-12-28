use super::*;
use serde_json::Value;

#[test]
fn the_starved_refusal_and_the_reshaping_line_fill_every_placeholder_in_both_languages() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let refused = starved_refusal("run-direct", &cases["full"], &cases["host"], cases["least"].as_u64().unwrap(), None, cases["waitedMilliseconds"].as_u64().unwrap());
    assert!(refused.contains("2048 MB") && refused.contains("1800 s") && refused.contains(" / ") && !refused.contains('{'), "{refused}");
    let row = &cases["reshaped"];
    let number = |key: &str| row[key].as_u64().unwrap();
    for language in ["en", "de"] {
        let line = reshaped_line(language, "run-direct", number("seconds"), number("available"), number("asked"), number("floor"));
        assert!(line.contains("1987 MB") && line.contains("8256 MB") && !line.contains('{'), "{line}");
    }
}
