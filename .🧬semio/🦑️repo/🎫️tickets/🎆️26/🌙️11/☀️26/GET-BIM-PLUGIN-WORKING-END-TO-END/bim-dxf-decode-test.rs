
fn collect_decoded_cursor(chunk: &[u8], step: f64) -> Result<Vec<Section>, PathError> {
    use crate::paths::{ChunkDecoder, ChunkEvent};
    let mut decoder = ChunkDecoder::new(chunk, step)?;
    let mut sections = Vec::new();
    let mut path = None;
    loop {
        match decoder.step()? {
            ChunkEvent::Paths { block, layer, style } => sections.push(Section::Paths { block, layer, style, paths: Vec::new() }),
            ChunkEvent::PathStart { closed } => path = Some(Path { closed, points: Vec::new() }),
            ChunkEvent::Point(point) => path.as_mut().unwrap().points.push(point),
            ChunkEvent::PathEnd => if let Some(Section::Paths { paths, .. }) = sections.last_mut() { paths.push(path.take().unwrap()); } else { panic!("path section") },
            ChunkEvent::Texts { block, layer, style } => sections.push(Section::Texts { block, layer, style, texts: Vec::new() }),
            ChunkEvent::Text(text) => if let Some(Section::Texts { texts, .. }) = sections.last_mut() { texts.push(text); } else { panic!("text section") },
            ChunkEvent::Inserts => sections.push(Section::Inserts(Vec::new())),
            ChunkEvent::Insert(insert) => if let Some(Section::Inserts(inserts)) = sections.last_mut() { inserts.push(insert); } else { panic!("insert section") },
            ChunkEvent::Progress => {}
            ChunkEvent::Done => return Ok(sections),
        }
    }
}

#[test]
fn chunk_cursor_matches_all_codec_vectors_and_refusals() {
    for case in list(&codec()["cases"]) {
        let step = number(&case["step"]);
        for chunk in list(&case["chunks"]) {
            let raw = bytes(chunk);
            assert_eq!(collect_decoded_cursor(&raw, step), decode_chunk(&raw, step));
        }
    }
    for case in list(&codec()["invalid"]) {
        let raw = bytes(&case["chunk"]);
        assert_eq!(collect_decoded_cursor(&raw, 1.0), decode_chunk(&raw, 1.0));
    }
}
