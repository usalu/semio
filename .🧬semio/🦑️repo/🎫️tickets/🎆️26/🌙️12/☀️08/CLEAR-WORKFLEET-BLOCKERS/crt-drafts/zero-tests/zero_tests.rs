//! 🕳️ A cargo test run in which every binary ran zero tests is a failed run: the guard of `repo cargo test`. Twin: `zeroTestsOfLinesV1` in the verdict module; vectors: `../🧪️tests/zero-tests.json`, judged by `../🧪️tests/🐍️zero-tests.py`.

/// 🔢️ Binaries that reported a `test result:` line and the tests they ran (passed plus failed).
pub fn totals(lines: &[&str]) -> (usize, u64) {
    let mut binaries = 0;
    let mut ran = 0;
    for line in lines {
        let Some(rest) = line.strip_prefix("test result: ") else { continue };
        let Some((_, rest)) = rest.split_once(". ") else { continue };
        if let (Some(passed), Some(failed)) = (rest.split_once(" passed;").and_then(|(head, _)| head.parse::<u64>().ok()), rest.split_once(" passed; ").and_then(|(_, tail)| tail.split_once(" failed;")).and_then(|(head, _)| head.parse::<u64>().ok())) {
            binaries += 1;
            ran += passed + failed;
        }
    }
    (binaries, ran)
}

/// 🕳️ True when at least one binary reported and none ran a test.
pub fn zero(lines: &[&str]) -> bool { let (binaries, ran) = totals(lines); binaries > 0 && ran == 0 }

#[cfg(test)]
#[test]
fn the_guard_is_judged_by_the_shared_vectors() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧪️tests/zero-tests.json")).unwrap();
    for row in rows {
        let lines: Vec<&str> = row["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
        let (binaries, ran) = totals(&lines);
        assert_eq!((binaries as u64, ran, zero(&lines)), (row["binaries"].as_u64().unwrap(), row["ran"].as_u64().unwrap(), row["zero"].as_bool().unwrap()), "{}", row["name"]);
    }
}
