
#[test]
fn incremental_loading_preserves_mixed_replay_order() {
    use semio_s_artifact_bim_model_underlay_kit::paths::{ChunkWriter, Insert, Path, Text, STYLE_LAYER};
    let text = Text { text: "Aä\nB".into(), matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], anchor: 2, fit: 2.5 };
    let path = Path { closed: false, points: vec![[0.0, 0.0], [1.0, 2.0], [3.0, 4.0]] };
    let mut writer = ChunkWriter::new(1.0);
    let mut chunks = writer.paths(None, Some(0), STYLE_LAYER, &[path.clone()]);
    chunks.extend(writer.paths(Some(7), None, STYLE_LAYER, &[path]));
    chunks.extend(writer.texts(Some(7), None, STYLE_LAYER, &[text.clone()]));
    chunks.extend(writer.insert(Insert { block: 7, layer: 0, style: STYLE_LAYER, matrix: [2.0, 0.0, 0.0, 3.0, 7.0, -4.0] }));
    chunks.extend(writer.texts(None, Some(0), STYLE_LAYER, &[text]));
    chunks.extend(writer.finish());
    let mut legacy_blocks = Blocks::new();
    let mut replay_blocks = Blocks::new();
    let mut legacy = Vec::new();
    let mut actual = Vec::new();
    let mut steps = 0;
    let mut pending: Option<(u32, u32, bool, bool, Vec<[f64; 2]>)> = None;
    for chunk in chunks {
        read_chunk(&mut legacy_blocks, &chunk, 1.0, &[0], &[], &mut |line| legacy.push((line.layer, line.style, line.text, line.closed, line.points.to_vec()))).unwrap();
        let mut loading = ChunkLoading::new(&chunk, 1.0).unwrap();
        let mut loading_steps = 0;
        let mut replay = loop {
            loading_steps += 1;
            if let Some(replay) = loading.step().unwrap() { break replay; }
            assert!(loading_steps < 10000);
        };
        assert!(loading_steps > 1);
        for _ in 0..10000 {
            let before = actual.len();
            let done = replay.step(&mut replay_blocks, &[0], &[], &mut |event| match event {
                ReplayEvent::Begin { layer, style, text, closed } => pending = Some((layer, style, text, closed, Vec::new())),
                ReplayEvent::Point(point) => pending.as_mut().unwrap().4.push(point),
                ReplayEvent::End => actual.push(pending.take().unwrap()),
                ReplayEvent::Stroke(line) => actual.push((line.layer, line.style, line.text, line.closed, line.points.to_vec())),
            }).unwrap();
            assert!(actual.len() - before <= 1);
            steps += 1;
            if done { break; }
        }
        assert!(replay.step(&mut replay_blocks, &[0], &[], &mut |_| panic!("already complete")).unwrap());
    }
    assert_eq!(actual, legacy);
    assert_eq!(replay_blocks, legacy_blocks);
    assert!(steps > actual.len());
}
