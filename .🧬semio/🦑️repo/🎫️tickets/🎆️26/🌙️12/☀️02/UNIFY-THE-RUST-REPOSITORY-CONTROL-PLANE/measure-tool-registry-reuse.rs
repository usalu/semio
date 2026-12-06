use std::hint::black_box;
use std::time::Instant;

fn main() {
    let source = semio_framework_tool_registry::SOURCE;
    let input = source.as_bytes().to_vec();
    let expected = semio_framework_tool_registry::authored()["tools"].as_array().unwrap().len();
    for shared in [false, true, true, false, false, true] {
        let start = Instant::now();
        for _ in 0..64 {
            let owned;
            let registry = if shared {
                semio_framework_tool_registry::execution(black_box(&input)).unwrap()
            } else {
                owned = serde_json::from_str::<serde_json::Value>(black_box(source)).unwrap();
                assert_eq!(black_box(input.as_slice()), source.as_bytes());
                &owned
            };
            assert_eq!(black_box(registry)["tools"].as_array().unwrap().len(), expected);
        }
        println!("{} {}", if shared { "shared" } else { "per-call" }, start.elapsed().as_nanos());
    }
}
