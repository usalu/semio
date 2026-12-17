//! 🛌️ The idle cache collector admission: below the disk reserve the collector is queued with a priority class, above it it stays opportunistic.
//! @see 🧬️schema/🔣️.json (priority and exit code)

use semio_framework_io_ordered_json::Json;

const POLICY: &str = include_str!("🧬️schema/🔣️.json");

/// 🎫️ The admission of the idle collector: queued with a priority class below the reserve, immediate above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan { Immediate, Queued { priority: String } }

fn policy() -> Json {
    let schema = Json::parse(POLICY).expect("closed idle admission policy");
    schema.get("const").cloned().expect("closed idle admission policy")
}

/// 🎫️ Plans the admission of the idle collector.
pub fn admission_plan(below_reserve: bool) -> Plan {
    if !below_reserve { return Plan::Immediate; }
    let priority = policy().get("admission").and_then(|row| row.get("belowReservePriority")).and_then(Json::as_str).expect("closed idle admission policy").to_string();
    Plan::Queued { priority }
}

/// 🚪️ The exit code of an idle collection that skipped something.
pub fn skipped_exit_code() -> i64 {
    match policy().get("admission").and_then(|row| row.get("skippedExitCode")) { Some(Json::Int(code)) => *code, _ => panic!("closed idle admission policy") }
}

#[cfg(test)]
#[path = "🧪️tests/🚪️admission/🦀️.rs"]
mod tests;
