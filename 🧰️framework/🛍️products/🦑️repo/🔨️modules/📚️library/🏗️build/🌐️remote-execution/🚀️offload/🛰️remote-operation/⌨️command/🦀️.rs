//! 🧭 Parses the dashboard's bounded named-worker test request.

use serde_json::{json, Value};
use std::io::{self, Read, Write};

const LAW: &str = include_str!("🧬️native-arguments.json");

fn parse(args: &[String]) -> Option<Value> {
    let [run, on, operation, separator, path] = args else { return None };
    let worker = on.strip_prefix("--on=")?;
    if run != "run" || worker.is_empty() || worker == "any" || operation != "test-file" || separator != "--" { return None; }
    Some(json!({"version":1,"worker":worker,"path":path}))
}

pub fn try_run(args: &[std::ffi::OsString]) -> Option<i32> {
    let law: Value = serde_json::from_str(LAW).ok()?;
    if args.len()!=1 || args[0]!=law["argument"].as_str()? { return None; }
    let maximum=law["maximumBytes"].as_u64()?;
    let mut bytes=Vec::new();
    if io::stdin().lock().take(maximum+1).read_to_end(&mut bytes).is_err() || bytes.len() as u64>maximum { return Some(2); }
    let Some(value)=serde_json::from_slice::<Vec<String>>(&bytes).ok().and_then(|input|parse(&input)) else { return Some(75); };
    Some(if writeln!(io::stdout().lock(),"{value}").is_ok() {0} else {1})
}

#[cfg(test)]
#[test]
fn dashboard_arguments_match_shared_vectors() {
    let fixture:Value=serde_json::from_str(include_str!("🧪️tests/native-arguments.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let args:Vec<String>=serde_json::from_value(row["args"].clone()).unwrap();
        assert_eq!(parse(&args).unwrap_or(Value::Null),row["result"],"{args:?}");
    }
}
