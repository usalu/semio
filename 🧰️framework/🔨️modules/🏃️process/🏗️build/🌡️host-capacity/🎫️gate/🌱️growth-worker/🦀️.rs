//! 🌱️ Protocol of the supplemental capacity worker.

use std::sync::LazyLock;
static CONTRACT_MISMATCH_EXIT:LazyLock<i32>=LazyLock::new(||{
    let schema:serde_json::Value=serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("growth worker protocol");
    schema["const"]["contractMismatchExit"].as_i64().expect("growth mismatch exit") as i32
});

/// 🚫️ The pre-admission incompatible growth contract exit.
pub fn contract_mismatch_exit()->i32{*CONTRACT_MISMATCH_EXIT}
