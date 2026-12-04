use std::{hint::black_box,time::Instant};
use semio_framework_pack_json::{parse,JsonMemberPolicy};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,PatternMatcher};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let data = std::fs::read_to_string(&args[0]).unwrap();
    let schema = std::fs::read_to_string(&args[1]).unwrap();
    let schema = parse(&schema,JsonMemberPolicy::Reject).unwrap();
    let schema = OwnedJsonSchemaValidator::compile_value(&schema["keySamples"]["sample"]).unwrap();
    let digest = "d".repeat(27);
    let matcher = PatternMatcher::compile("^[0-9a-f]{4,64}$").unwrap();
    for _ in 0..10 {
        let start = Instant::now();
        let value = parse(black_box(&data),JsonMemberPolicy::Reject).unwrap();
        let parse_ms = start.elapsed().as_secs_f64()*1000.0;
        black_box(&value);
        let start = Instant::now();
        let observed = schema.validate_document_observing(black_box(&data),&Default::default(),&||false).unwrap();
        let validation_ms = start.elapsed().as_secs_f64()*1000.0;
        black_box(&observed);
        let start = Instant::now();
        for _ in 0..24_000 { assert_eq!(matcher.is_match_with_cancellation(black_box(&digest),&||false), Some(true)); }
        let pattern_ms = start.elapsed().as_secs_f64()*1000.0;
        println!("{parse_ms:.3} {validation_ms:.3} {pattern_ms:.3}");
    }
}
