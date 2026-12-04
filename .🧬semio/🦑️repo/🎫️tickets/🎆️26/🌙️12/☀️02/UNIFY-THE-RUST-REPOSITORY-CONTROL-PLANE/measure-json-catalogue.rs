use semio_framework_pack_json::{parse, JsonMemberPolicy};
use std::io::{self, Read};
use std::time::Instant;

fn main() {
    let mut document = String::new();
    io::stdin().read_to_string(&mut document).unwrap();
    let started = Instant::now();
    let catalogue = parse(&document, JsonMemberPolicy::Reject).unwrap();
    println!("{} members in {} microseconds", catalogue.as_object().unwrap().len(), started.elapsed().as_micros());
}
