//! 🧪️ Proves public option precedence against the neutral prune-route cases.

use super::Command;
use serde_json::Value;

#[test]
fn selects_native_verification_and_pruning() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("native-prune-route.json")).unwrap();
    for row in rows {
        let arguments: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
        let actual = match Command::parse(&arguments) {
            Ok(Some(Command::Inspect(_))) => ("inspect", false),
            Ok(Some(Command::Prune { accept_new })) => ("prune", accept_new),
            Ok(None) => ("fallback", false),
            Err(_) => ("refuse", false),
        };
        assert_eq!(actual, (row["mode"].as_str().unwrap(), row["acceptNew"].as_bool().unwrap()));
    }
}
