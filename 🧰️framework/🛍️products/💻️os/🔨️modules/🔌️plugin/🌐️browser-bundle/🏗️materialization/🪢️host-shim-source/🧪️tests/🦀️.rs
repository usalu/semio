//! 🪢️ The native browser host answers every shared vector exactly as the generated browser shim does (`🟦️.ts` runs the same file).

use super::*;
use semio_framework_value::serde_json::{self, Value};

const VECTORS: &str = include_str!("🔣️.json");

fn turn(value: &Value) -> CheckedOutTurn {
    CheckedOutTurn { deadline_us: value["deadlineUs"].as_u64().unwrap(), cancelled: value["cancelled"].as_bool().unwrap(), maximum_capacity_bytes: value["maximumCapacityBytes"].as_u64().unwrap(), maximum_items: value["maximumItems"].as_u64().unwrap() }
}

fn kind(name: &str) -> OperationReturnAllocation {
    match name {
        "bytes" => OperationReturnAllocation::Bytes,
        "string-bytes" => OperationReturnAllocation::StringBytes,
        "u64-list" => OperationReturnAllocation::U64List,
        "ui-patch-list" => OperationReturnAllocation::UiPatchList,
        "patch-op-list" => OperationReturnAllocation::PatchOpList,
        "effect-list" => OperationReturnAllocation::EffectList,
        "presence-update-list" => OperationReturnAllocation::PresenceUpdateList,
        "string-pair-list" => OperationReturnAllocation::StringPairList,
        other => panic!("unknown return allocation {other}"),
    }
}

fn outcome(result: Result<(), &'static str>) -> Value {
    result.map_or_else(|refusal| Value::from(refusal), |()| Value::from("ok"))
}

#[test]
fn the_native_host_answers_every_vector_like_the_browser_shim() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let reads: Vec<u64> = case["clock"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        let mut index = 0usize;
        let host = NativeBrowserHost::new(move || { let value = reads[index.min(reads.len() - 1)]; index += 1; Some(value) }, || 0);
        let checked_out = turn(case.get("turn").unwrap_or(&vectors["turn"]));
        for step in case["steps"].as_array().unwrap() {
            let arg = |index: usize| step["args"][index].as_u64().unwrap();
            let actual = match step["call"].as_str().unwrap() {
                "checkout" => outcome(host.checkout(checked_out)),
                "return" => outcome(host.return_turn()),
                "operationBegin" => host.operation_begin().map_or_else(|code| serde_json::json!({ "err": code }), |bytes| serde_json::json!({ "ok": bytes })),
                "operationProgress" => Value::from(host.operation_progress(arg(0), arg(1), arg(2))),
                "operationAllocation" => Value::from(host.operation_allocation(arg(0), arg(1), arg(2), arg(3))),
                "operationReserveReturn" => Value::from(host.operation_reserve_return(kind(step["args"][0].as_str().unwrap()), arg(1))),
                "operationFinish" => Value::from(host.operation_finish(arg(0))),
                "operationClockUs" => host.operation_clock_us(0).map_or(Value::Null, Value::from),
                "actorExecutionClockUs" => host.actor_execution_clock_us(0).map_or(Value::Null, Value::from),
                "log" => { host.log(step["args"][0].as_str().unwrap(), step["args"][1].as_str().unwrap()); Value::from("ok") }
                "takeActorFault" => host.take_actor_fault().map_or(Value::Null, Value::from),
                other => panic!("unknown vector call {other}"),
            };
            assert_eq!(actual, step["expect"], "{} — {}", case["name"], step["call"]);
        }
    }
}

#[test]
fn a_reported_fault_is_kept_for_every_later_call() {
    let host = NativeBrowserHost::new(|| Some(1), || 0);
    let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.guest-panic"), "boom").with_param("export", "reactor.poll");
    host.report_fault(&semio_framework_diagnostic::encode_fault_bytes(&fault));
    assert_eq!(host.guest_fault(), Some(fault));
}
