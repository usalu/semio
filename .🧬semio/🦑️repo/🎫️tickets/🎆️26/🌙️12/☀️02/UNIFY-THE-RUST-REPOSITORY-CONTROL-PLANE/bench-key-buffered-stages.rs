use std::{hint::black_box,time::Instant};
use semio_framework_pack_json::{parse,JsonMemberPolicy};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,parse_bounded_buffer,JsonBufferBounds};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let data = std::fs::read_to_string(&args[0]).unwrap();
    let contract = std::fs::read_to_string(&args[1]).unwrap();
    let body = JsonBufferBounds {maximum_bytes:1_048_576,maximum_depth:4,maximum_entries:400};
    let compact = JsonBufferBounds {maximum_bytes:262_144,maximum_depth:32,maximum_entries:1024};
    for _ in 0..15 {
        let start=Instant::now();
        let static_contract=parse(black_box(&contract),JsonMemberPolicy::Reject).unwrap();
        let old_contract_ms=start.elapsed().as_secs_f64()*1000.0;
        let start=Instant::now();
        let new_contract=parse_bounded_buffer(black_box(&contract),compact,&||false).unwrap();
        let contract_ms=start.elapsed().as_secs_f64()*1000.0;
        assert_eq!(static_contract,new_contract);
        let start=Instant::now();
        let check=OwnedJsonSchemaValidator::compile_value(&new_contract["keySamples"]["sample"]).unwrap();
        let compile_ms=start.elapsed().as_secs_f64()*1000.0;
        let start=Instant::now();
        black_box(semio_framework_hash::sha256_hex(black_box(data.as_bytes())));
        let hash_ms=start.elapsed().as_secs_f64()*1000.0;
        let start=Instant::now();
        let value=parse_bounded_buffer(black_box(&data),body,&||false).unwrap();
        let decode_ms=start.elapsed().as_secs_f64()*1000.0;
        let start=Instant::now();
        black_box(check.validate_value_observing(&value,&Default::default(),&||false).unwrap());
        let validation_ms=start.elapsed().as_secs_f64()*1000.0;
        println!("{old_contract_ms:.3} {contract_ms:.3} {compile_ms:.3} {hash_ms:.3} {decode_ms:.3} {validation_ms:.3}");
    }
}
