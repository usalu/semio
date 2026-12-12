//! 🧮️ Native host-capacity evaluator: reads a JSON array of `{policy,host,ledger,waiters,now}` from stdin and writes one evaluation per case, the counterpart of `SEMIO_NATIVE_CAPACITY_EVALUATOR`.
//!
//! 🧭️ Reaches the decision through the repo CLI test seam only; see `../../📏️decision/🧪️tests/🟦️.ts`.

use semio_framework_repo_cli::repo_cli::test_seam::host_capacity::evaluate;
use serde_json::Value;
use std::io::{Read, Write};

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).expect("stdin");
    let cases: Vec<Value> = serde_json::from_str(&text).expect("corpus");
    let rows: Vec<Value> = cases.iter().map(|case| {
        let list = |field: &str| case[field].as_array().cloned().unwrap_or_default();
        evaluate(&case["policy"], &case["host"], &list("ledger"), &list("waiters"), case["now"].as_f64().unwrap_or_default(), &|| false).unwrap_or(Value::Null)
    }).collect();
    std::io::stdout().write_all(serde_json::to_string(&rows).expect("rows").as_bytes()).expect("stdout");
}
