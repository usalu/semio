//! 🛰️ Asks the offload module how many action slots the fleet has free before the Cargo grant is sized, so a build whose compiler units the fleet takes is granted the jobs of the fleet and not the memory of one compiler unit per job.
use semio_framework_capacity_run_request::cargo;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Stdio};

/// 🏁️ Where the verb of the fleet probe lives, relative to the checkout.
/// @see ../../../../../../🌐️remote-execution/🚀️offload/🛰️fleet-grant/🏁️entry.ts
pub const ENTRY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️fleet-grant/🏁️entry.ts";

/// 🛰️ The free slots an answer of the probe names (`{"<fleetSlotsEnvironment>":"<n>"}`); `None` for an empty object, a malformed answer or no free slot.
pub fn slots(answer: &str) -> Option<u64> {
    let value: Value = serde_json::from_str(answer.trim()).ok()?;
    value.get(cargo::fleet_slots_variable())?.as_str()?.parse::<u64>().ok().filter(|slots| *slots > 0)
}

/// 🛰️ Runs the probe once; `None` (the local grant) when the runtime, the verb or the answer is missing or no slot is free.
pub fn probe(root: &Path) -> Option<u64> {
    let runtime = js_runtime::runtime(&|name| std::env::var(name).ok())?;
    let run = Command::new(runtime).arg(root.join(ENTRY)).env("SEMIO_WORKSPACE_ROOT", root).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    run.status.success().then(|| slots(&String::from_utf8_lossy(&run.stdout))).flatten()
}

/// 🛰️ Exports the free fleet slots into this process for the grant of the invocation that follows; a value the caller set stays (it is the operator's word), an unanswered probe removes none and sets none.
pub fn export(root: &Path) {
    let name = cargo::fleet_slots_variable();
    if std::env::var_os(name).is_some() || std::env::var("SEMIO_UNIT_CACHE").is_ok_and(|value| value == "off") { return; }
    if let Some(slots) = probe(root) { std::env::set_var(name, slots.to_string()); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_positive_slot_count_of_the_policy_variable_is_an_answer() {
        let name = cargo::fleet_slots_variable();
        assert_eq!(slots(&format!("{{\"{name}\":\"105\"}}\n")), Some(105));
        for refused in ["{}", "", "not json", &format!("{{\"{name}\":\"0\"}}"), &format!("{{\"{name}\":105}}"), &format!("{{\"{name}\":\"-3\"}}"), "{\"OTHER\":\"4\"}"] {
            assert_eq!(slots(refused), None, "{refused}");
        }
    }
}
