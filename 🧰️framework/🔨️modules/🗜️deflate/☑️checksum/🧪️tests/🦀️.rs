//! 🧪️ Shared vectors for segmented CRC-32 and Adler-32.

use super::{adler32_update, crc32_update};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Corpus {
    chunk_sizes: Vec<usize>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Case {
    length: usize,
    multiplier: u8,
    offset: u8,
    seed_crc: u32,
    seed_adler: u32,
    crc: u32,
    adler: u32,
}

#[test]
fn streaming_checksums_match_zlib_for_every_partition() {
    let corpus: Corpus = serde_json::from_str(include_str!("vectors.json")).unwrap();
    for case in corpus.cases {
        let input: Vec<u8> = (0..case.length)
            .map(|index| (index as u8).wrapping_mul(case.multiplier).wrapping_add(case.offset))
            .collect();
        assert_eq!(crc32_update(case.seed_crc, &input), case.crc, "length {}", case.length);
        assert_eq!(adler32_update(case.seed_adler, &input), case.adler, "length {}", case.length);
        for size in &corpus.chunk_sizes {
            assert_eq!(input.chunks(*size).fold(case.seed_crc, crc32_update), case.crc, "CRC chunk {size}");
            assert_eq!(input.chunks(*size).fold(case.seed_adler, adler32_update), case.adler, "Adler chunk {size}");
        }
    }
}
