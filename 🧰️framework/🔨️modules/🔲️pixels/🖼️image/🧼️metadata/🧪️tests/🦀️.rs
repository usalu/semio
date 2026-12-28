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
