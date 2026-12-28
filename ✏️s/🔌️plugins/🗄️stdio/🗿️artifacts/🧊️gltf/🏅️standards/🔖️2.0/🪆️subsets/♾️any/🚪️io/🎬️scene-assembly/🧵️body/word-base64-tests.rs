use super::*;

#[test]
fn words_match_independent_base64_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("word-base64.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let bits: Vec<u32> = case["bits"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        let floats: Vec<f32> = bits.iter().copied().map(f32::from_bits).collect();
        let encoded = case["base64"].as_str().unwrap();
        assert_eq!(float_base64(&floats), encoded);
        let mut output = String::from(r#"{"mode":"triangles""#);
        append_float_member(&mut output, "positions", &floats);
        output.push_str(r#","indices":"#);
        append_word_buffer(&mut output, "u32", bits.iter().map(|value| value.to_le_bytes()));
        output.push('}');
        let expected = format!(r#"{{"mode":"triangles","positions":{{"f32":"{encoded}"}},"indices":{{"u32":"{encoded}"}}}}"#);
        assert_eq!(output, expected);
    }
}
