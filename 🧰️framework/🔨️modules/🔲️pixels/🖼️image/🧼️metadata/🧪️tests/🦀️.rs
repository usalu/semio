use super::*;

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex")).collect()
}

fn traced(bytes: &[u8], traces: &[Vec<u8>]) -> bool {
    traces.iter().any(|trace| bytes.windows(trace.len()).any(|window| window == trace.as_slice()))
}

#[test]
fn every_shared_case_is_cleaned_byte_for_byte_whole_and_in_small_steps() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let traces: Vec<Vec<u8>> = law["traces"].as_array().unwrap().iter().map(|trace| hex(trace.as_str().unwrap())).collect();
    for row in law["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (source, cleaned) = (hex(row["source"].as_str().unwrap()), hex(row["cleaned"].as_str().unwrap()));
        assert_eq!(remove_image_metadata(&source), cleaned, "{name}");
        for step in [1, 7] {
            let mut job = MetadataRemovalJob::new(&source);
            let mut consumed = 0;
            while !job.advance(&source, step) {
                assert!(job.consumed() > consumed, "{name}");
                consumed = job.consumed();
            }
            let image = job.finish_image().expect("done");
            assert_eq!(image.to_vec(&source), cleaned, "{name} {step}");
            let view = image.view(&source);
            let mut chunked = vec![0; view.byte_len()];
            for (index, chunk) in chunked.chunks_mut(5).enumerate() {
                assert_eq!(view.read_bytes(index * 5, chunk), chunk.len(), "{name}");
            }
            assert_eq!(chunked, cleaned, "{name} {step}");
        }
        assert!(!traced(&cleaned, &traces), "{name}");
        assert_eq!(remove_image_metadata(&cleaned), cleaned, "{name}");
    }
}

#[test]
fn every_cut_and_every_damaged_byte_finishes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for row in law["cases"].as_array().unwrap() {
        let source = hex(row["source"].as_str().unwrap());
        for cut in 0..source.len() {
            remove_image_metadata(&source[..cut]);
            let mut damaged = source.clone();
            damaged[cut] = 0xff;
            remove_image_metadata(&damaged);
        }
    }
}

#[test]
fn cleaned_byte_windows_seek_backward_across_kept_and_rewritten_runs() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for row in law["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (source, expected) = (hex(row["source"].as_str().unwrap()), hex(row["cleaned"].as_str().unwrap()));
        let mut job = MetadataRemovalJob::new(&source);
        while !job.advance(&source, 7) {}
        let image = job.finish_image().unwrap();
        for at in (0..=expected.len() + 1).rev().chain([usize::MAX]) {
            for size in [0usize, 1, 7, 31] {
                let mut actual = [0xa5; 31];
                let window = expected.get(at..at.saturating_add(size).min(expected.len())).unwrap_or_default();
                let read = image.read_at(&source, at, &mut actual[..size]);
                assert_eq!(read, window.len(), "{name} at {at}, size {size}");
                assert_eq!(&actual[..read], window, "{name} at {at}, size {size}");
                assert!(actual[read..].iter().all(|byte| *byte == 0xa5));
            }
        }
    }
}

#[test]
fn an_animated_webp_frame_with_many_private_subchunks_yields_between_turns() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let fixture = &law["animatedChunks"];
    let row = law["cases"].as_array().unwrap().iter().find(|row| row["name"] == fixture["base"]).unwrap();
    let original = hex(row["source"].as_str().unwrap());
    let frame = original.windows(4).position(|bytes| bytes == b"ANMF").unwrap();
    let children = frame + 24;
    let repetitions = fixture["repetitions"].as_u64().unwrap() as usize;
    let mut expanded = original[..children].to_vec();
    for _ in 0..repetitions {
        expanded.extend_from_slice(b"JUNK\0\0\0\0");
    }
    expanded.extend_from_slice(&original[children..]);
    let length = (expanded.len() - 8) as u32;
    let frame_length = little32(&original, frame + 4) as u32 + (repetitions * 8) as u32;
    expanded[4..8].copy_from_slice(&length.to_le_bytes());
    expanded[frame + 4..frame + 8].copy_from_slice(&frame_length.to_le_bytes());
    let mut job = MetadataRemovalJob::new(&expanded);
    let mut turns = 0;
    let mut previous = 0;
    while !job.advance(&expanded, fixture["stepBytes"].as_u64().unwrap() as usize) {
        assert!(job.consumed() > previous);
        previous = job.consumed();
        turns += 1;
    }
    assert!(turns >= fixture["minimumTurns"].as_u64().unwrap());
    assert_eq!(job.finish_image().unwrap().to_vec(&expanded), hex(row["cleaned"].as_str().unwrap()));
}
