//! 🧪️ Checks native runtime selection against the shared policy fixture.

use super::runtime_commands;
use serde_json::{Value, json};

#[test]
fn selects_authored_commands_in_order() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("native-runtime.json")).unwrap();
    for row in rows {
        let result = runtime_commands(row["source"].as_str().unwrap())
            .map(|(executable, commands)| json!({ "executable": executable, "commands": commands }));
        assert_eq!(result.unwrap_or(Value::Null), row["expected"], "{}", row["case"]);
    }
}
