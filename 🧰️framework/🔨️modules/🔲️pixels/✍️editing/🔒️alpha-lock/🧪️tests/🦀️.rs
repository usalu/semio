use super::{lock_alpha, lock_pixel};

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().expect("pixels").iter().flat_map(|pixel| pixel.as_array().expect("pixel").iter().map(|channel| channel.as_u64().expect("channel") as u8)).collect()
}

#[test]
fn a_locked_edit_keeps_every_alpha() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let before = bytes(&fixture["before"]);
    for case in fixture["cases"].as_array().expect("cases") {
        let color: Vec<u8> = case["color"].as_array().expect("color").iter().map(|channel| channel.as_u64().expect("channel") as u8).collect();
        let mut after = color.repeat(before.len() / 4);
        assert!(lock_alpha(&before, &mut after), "{}", case["name"]);
        assert_eq!(after, bytes(&case["expected"]), "{}", case["name"]);
    }
    let mut after = bytes(&fixture["erasing"]["after"]);
    lock_alpha(&before, &mut after);
    assert_eq!(after, bytes(&fixture["erasing"]["expected"]));
}

#[test]
fn an_unchanged_pixel_reports_no_change() {
    let mut after = [1, 2, 3, 200];
    assert!(!lock_pixel(&[1, 2, 3, 9], &mut after));
    assert_eq!(after, [1, 2, 3, 9]);
}
