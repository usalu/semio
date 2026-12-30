use super::Stage;

#[test]
fn staged_utf8_matches_independent_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️stage.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let chunks = case["chunks"].as_array().unwrap();
        let mut stage = Stage::default();
        let mut output = String::new();
        let mut valid = true;
        for (index, chunk) in chunks.iter().enumerate() {
            let bytes: Vec<u8> = chunk.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
            stage.fill()[..bytes.len()].copy_from_slice(&bytes);
            stage.record(bytes.len()).unwrap();
            if stage.prepare(index + 1 == chunks.len()).is_err() {
                valid = false;
                break;
            }
            output.push_str(stage.text());
            assert!(stage.fill().is_empty());
            stage.finish_append();
        }
        assert_eq!(valid, case["valid"].as_bool().unwrap(), "{}", case["name"]);
        if valid { assert_eq!(output, case["text"].as_str().unwrap(), "{}", case["name"]); }
    }
}

#[test]
fn stage_refuses_overfill_and_wrong_phase_without_changing_content() {
    let mut stage = Stage::default();
    assert!(stage.record(4097).is_err());
    assert_eq!(stage.fill().len(), 4096);
    stage.fill()[..2].copy_from_slice(b"ok");
    stage.record(2).unwrap();
    stage.prepare(false).unwrap();
    assert!(stage.record(1).is_err());
    assert!(stage.prepare(false).is_err());
    assert_eq!(stage.text(), "ok");
    stage.finish_append();
    assert_eq!(stage.fill().len(), 4096);
}

#[test]
fn four_byte_scalar_crosses_the_last_stage_byte() {
    let mut stage = Stage::default();
    stage.fill()[..4095].fill(b'a');
    stage.fill()[4095] = 0xf0;
    stage.record(4096).unwrap();
    stage.prepare(false).unwrap();
    assert_eq!(stage.text(), "a".repeat(4095));
    stage.finish_append();
    assert_eq!(stage.fill().len(), 4095);
    stage.fill()[..3].copy_from_slice(&[0x9f, 0x8c, 0x8d]);
    stage.record(3).unwrap();
    stage.prepare(true).unwrap();
    assert_eq!(stage.text(), "🌍");
    stage.finish_append();
    assert_eq!(stage.fill().len(), 4096);
}
