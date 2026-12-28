//! 🧪️ Chunked reads: the fixture's pieces, a value over the host answer ceiling, a change underneath and a wrong digest.

use super::*;

fn read(value: &mut ChunkedValue, join: &mut ChunkedReadJoin, length: u64) -> Result<bool, ChunkedReadRefusal> {
    let (answer, _) = value.answer(join.offset(), length);
    join.push(&answer)
}

#[test]
fn the_fixture_value_arrives_in_its_pieces() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture parses");
    let text = law["value"].as_str().unwrap();
    let mut value = ChunkedValue::new("pack".into(), law["revision"].as_u64().unwrap(), text.as_bytes().to_vec());
    let mut join = ChunkedReadJoin::default();
    for (index, piece) in law["pieces"].as_array().unwrap().iter().enumerate() {
        let (answer, done) = value.answer(join.offset(), law["length"].as_u64().unwrap());
        let body = &answer[answer.iter().position(|byte| *byte == b'\n').unwrap() + 1..];
        assert_eq!(body, piece.as_str().unwrap().as_bytes());
        assert_eq!(done, index + 1 == law["pieces"].as_array().unwrap().len());
        assert!(String::from_utf8_lossy(&answer).contains(law["sha256"].as_str().unwrap()));
        assert_eq!(join.push(&answer), Ok(done));
    }
    assert_eq!(join.finish().unwrap(), text.as_bytes());
}

#[test]
fn a_value_over_32_megabytes_is_read_whole_in_pieces_under_the_ceiling() {
    let synthetic: Vec<u8> = (0..33 * 1024 * 1024_u32).map(|index| (index.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
    let mut value = ChunkedValue::new("files".into(), 1, encode_document_files(&synthetic, b"log"));
    let mut join = ChunkedReadJoin::default();
    let mut pieces = 0;
    loop {
        let (answer, _) = value.answer(join.offset(), CHUNKED_READ_BYTES);
        assert!(answer.len() < 8 * 1024 * 1024);
        pieces += 1;
        if join.push(&answer).expect("an unchanged value joins") {
            break;
        }
        assert!(join.fraction() > 0.0 && join.fraction() < 1.0);
    }
    assert_eq!(pieces, 9);
    let (pack, spr) = decode_document_files(&join.finish().expect("digest holds")).expect("files decode");
    assert!(pack == synthetic && spr == b"log");
}

#[test]
fn a_change_underneath_the_read_is_refused_so_it_starts_again() {
    let mut before = ChunkedValue::new("pack".into(), 1, vec![1; 32]);
    let mut after = ChunkedValue::new("pack".into(), 2, vec![2; 32]);
    assert!(before.matches("pack", 1) && !before.matches("pack", 2) && !before.matches("dsl", 1));
    let mut join = ChunkedReadJoin::default();
    assert_eq!(read(&mut before, &mut join, 16), Ok(false));
    assert_eq!(read(&mut after, &mut join, 16), Err(ChunkedReadRefusal::Changed));
    let mut again = ChunkedReadJoin::default();
    while !read(&mut after, &mut again, 16).unwrap() {}
    assert_eq!(again.finish().unwrap(), vec![2; 32]);
}

#[test]
fn a_piece_that_does_not_match_the_digest_is_refused() {
    let mut value = ChunkedValue::new("pack".into(), 1, vec![3; 8]);
    let (mut answer, _) = value.answer(0, 8);
    *answer.last_mut().unwrap() = 4;
    let mut join = ChunkedReadJoin::default();
    assert_eq!(join.push(&answer), Ok(true));
    assert_eq!(join.finish().unwrap_err(), ChunkedReadRefusal::Digest);
}

#[test]
fn a_held_value_lapses_when_its_source_moves_or_the_read_goes_quiet() {
    let mut value = ChunkedValue::new("files|None".into(), 3, vec![7; 16]);
    assert!(value.lapses(|_| 4));
    for _ in 1..CHUNKED_READ_IDLE_COMMANDS {
        assert!(!value.lapses(|key| if key.starts_with("files|") { 3 } else { 0 }));
    }
    value.answer(0, 8);
    for _ in 0..CHUNKED_READ_IDLE_COMMANDS {
        assert!(!value.lapses(|_| 3));
    }
    assert!(value.lapses(|_| 3));
}
