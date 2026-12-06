//! 🏭️ Native stdin driver of the host-capacity decision: reads the cases of 🧬️schema.json and prints their evaluations, so the TypeScript decision tests can compare both implementations.
//! @see ./🧬️schema.json

use semio_framework_capacity_decision::evaluate;
use serde_json::Value;
use std::io::{Read, Write};

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("stdin");
    let cases: Vec<Value> = serde_json::from_str(&input).expect("cases");
    let rows = |case: &Value, key: &str| case[key].as_array().cloned().unwrap_or_default();
    let evaluations: Vec<Value> = cases.iter().map(|case| {
        evaluate(&case["policy"], &case["host"], &rows(case, "ledger"), &rows(case, "waiters"), case["now"].as_f64().unwrap_or_default(), &|| false).unwrap_or(Value::Null)
    }).collect();
    std::io::stdout().write_all(serde_json::to_string(&evaluations).expect("json").as_bytes()).expect("stdout");
}
