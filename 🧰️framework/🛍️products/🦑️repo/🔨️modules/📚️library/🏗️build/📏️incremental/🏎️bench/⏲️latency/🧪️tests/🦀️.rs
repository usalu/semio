use super::*;
use std::path::Path;
use std::process::Command;

#[test]
fn latency_profiles_and_thresholds_agree_with_the_independent_python_oracle() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find_map(|directory| directory.join(file!()).canonicalize().ok()).unwrap();
    let tests = source.parent().unwrap();
    let module = tests.parent().unwrap();
    let python = std::env::var_os("SEMIO_TEST_PYTHON").unwrap_or_else(|| if cfg!(windows) { "python".into() } else { "python3".into() });
    let output = Command::new(python).arg("-I").arg(tests.join("🐍️.py"))
        .arg(module.join("🧬️schema/🔣️.json")).arg(module.join("🎯️budgets/🔣️.json")).arg(tests.join("🔣️.json"))
        .output().expect("independent latency oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let expected: Value = serde_json::from_slice(&output.stdout).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let equal = |actual: &Value, oracle: &Value| {
        fn equivalent(left: &Value, right: &Value) -> bool {
            match (left, right) {
                (Value::Number(left), Value::Number(right)) => left.as_f64() == right.as_f64(),
                (Value::Array(left), Value::Array(right)) => left.len() == right.len() && left.iter().zip(right).all(|(left, right)| equivalent(left, right)),
                (Value::Object(left), Value::Object(right)) => left.len() == right.len() && left.iter().all(|(key, value)| right.get(key).is_some_and(|expected| equivalent(value, expected))),
                _ => left == right,
            }
        }
        assert!(equivalent(actual, oracle), "actual: {actual}\nexpected: {oracle}");
    };
    for (row, want) in array(&fixture["observe"]).iter().zip(array(&expected["observe"])) {
        let mut stream = b"noise\n{broken\n".to_vec();
        for document in array(&row["documents"]) {
            let mut document = document.clone();
            document["version"] = json!(1);
            serde_json::to_writer(&mut stream, &document).unwrap();
            stream.push(b'\n');
        }
        equal(&observe(&stream, number(&row["wall"])), want);
    }
    for (row, want) in array(&fixture["judge"]).iter().zip(array(&expected["judge"])) {
        let command = array(&BUDGETS["commands"]).iter().find(|command| command["id"] == row["command"]).unwrap();
        equal(&verdict(&[&row["observation"]], command, number(&row["factor"])), want);
    }
}
