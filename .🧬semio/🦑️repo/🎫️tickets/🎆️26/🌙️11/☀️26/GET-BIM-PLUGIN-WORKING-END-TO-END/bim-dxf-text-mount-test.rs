
#[test]
fn text_only_chunks_replay_in_bounded_turns_with_matching_styles() {
    use semio_s_artifact_bim_model_underlay_kit::paths::{ChunkWriter, Section, Text, STYLE_LAYER};
    let text = |value: &str| Text { text: value.into(), matrix: [2.0, 0.0, 0.0, 3.0, 7.0, -4.0], anchor: 6, fit: 2.5 };
    let mut writer = ChunkWriter::new(1.0);
    let mut chunks = writer.texts(None, Some(0), STYLE_LAYER, &[text("Aä\nB"), text("longer")]);
    chunks.extend(writer.finish());
    assert_eq!(chunks.len(), 1);
    let mut expected = Vec::new();
    read_chunk(&mut Blocks::new(), &chunks[0], 1.0, &[0], &[], &mut |line| expected.push((line.layer, line.style, line.points.to_vec()))).unwrap();
    let mut sections = semio_s_artifact_bim_model_underlay_kit::paths::decode_chunk(&chunks[0], 1.0).unwrap();
    let Section::Texts { block: None, layer, style, texts } = sections.pop().unwrap() else { panic!("direct text") };
    assert!(sections.is_empty());
    let layer = layer.unwrap_or(0);
    let mut replay = TextReplay::new(texts, layer, style_of(&[0], style, layer, None).unwrap(), false);
    let mut actual = Vec::new();
    for _ in 0..1000 {
        let before = actual.len();
        let done = replay.step(&mut |line| actual.push((line.layer, line.style, line.points.to_vec())));
        assert!(actual.len() - before <= 1);
        if done { break; }
    }
    assert_eq!(actual, expected);
    assert!(replay.step(&mut |_| panic!("already complete")));
    let mut sections = semio_s_artifact_bim_model_underlay_kit::paths::decode_chunk(&chunks[0], 1.0).unwrap();
    let Section::Texts { texts, .. } = sections.pop().unwrap() else { panic!("direct text") };
    let mut hidden = TextReplay::new(texts, 0, 0, true);
    assert!(!hidden.step(&mut |_| panic!("hidden")));
    assert!(hidden.step(&mut |_| panic!("hidden")));
}
