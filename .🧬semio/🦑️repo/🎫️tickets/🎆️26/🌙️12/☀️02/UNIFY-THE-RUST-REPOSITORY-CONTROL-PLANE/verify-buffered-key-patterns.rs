use semio_framework_schema_validator::PatternMatcher;

fn main() {
    let source = std::env::args_os().nth(1).unwrap();
    let cases: serde_json::Value = serde_json::from_slice(&std::fs::read(source).unwrap()).unwrap();
    let cases = cases.as_array().unwrap();
    for row in cases {
        let pattern = row["pattern"].as_str().unwrap();
        let value = row["atom"].as_str().unwrap().repeat(row["count"].as_u64().unwrap() as usize) + row["suffix"].as_str().unwrap();
        let matcher = PatternMatcher::compile(pattern).unwrap();
        let expected = row["expected"].as_bool().unwrap();
        assert_eq!(matcher.is_match(&value), expected, "{pattern}");
        assert_eq!(matcher.is_match_with_cancellation(&value, &|| false), Some(expected), "{pattern}");
        if let Some(after) = row["cancelAfterPolls"].as_u64() {
            let polls = std::cell::Cell::new(0);
            let stop = || { polls.set(polls.get() + 1); polls.get() >= after };
            assert_eq!(matcher.is_match_with_cancellation(&value,&stop),None,"{pattern}");
            assert_eq!(polls.get(),after);
        }
    }
    println!("{} Rust pattern vectors passed",cases.len());
}
