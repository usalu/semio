//! 🧪️ Controlled child preserves the caller's cancellation and exit.

use super::run_controlled_child;
use std::process::Command;

#[test]
fn owned_child_observes_cancellation_and_returns_the_real_exit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("controlled-child.json")).unwrap();
    assert_eq!(run_controlled_child(Command::new("no-such-owned-child"), &|| true), fixture["cancelledExit"].as_i64().unwrap() as i32);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.arg("--help");
    assert_eq!(run_controlled_child(command, &|| false), fixture["successExit"].as_i64().unwrap() as i32);
}
