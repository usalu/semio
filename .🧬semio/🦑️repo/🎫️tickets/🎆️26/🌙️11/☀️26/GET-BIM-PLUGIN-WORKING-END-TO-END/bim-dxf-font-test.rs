
#[test]
fn text_stroke_cursor_preserves_whole_renderer_and_yields_per_turn() {
    use crate::stroke_font::StrokeCursor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️font-cursor.json")).expect("font cursor fixture");
    for row in fixture["cases"].as_array().unwrap() {
        let text = Text {
            text: row["text"].as_str().unwrap().to_owned(),
            matrix: serde_json::from_value(row["matrix"].clone()).unwrap(),
            anchor: row["anchor"].as_u64().unwrap() as u8,
            fit: row["fit"].as_f64().unwrap() as f32,
        };
        let mut whole = Vec::new();
        strokes(&text, |line| whole.push(line.to_vec()));
        let mut cursor = StrokeCursor::new();
        let mut sliced = Vec::new();
        let mut complete = false;
        for _ in 0..(text.text.len() + 1) * 40 + 100 {
            let before = sliced.len();
            complete = cursor.step(&text, &mut |line| sliced.push(line.to_vec()));
            assert!(sliced.len() - before <= 1);
            if complete { break; }
        }
        assert!(complete);
        assert_eq!(sliced, whole, "{}", row["text"]);
        assert!(cursor.step(&text, &mut |_| panic!("completed cursor emitted")));
    }
}
