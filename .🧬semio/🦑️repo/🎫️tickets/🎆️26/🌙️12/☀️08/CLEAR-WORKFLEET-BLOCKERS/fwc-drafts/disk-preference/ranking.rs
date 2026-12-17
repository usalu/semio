//! 🎯️ Ranks the available workers over the issued fleet observations.

use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator};
use serde_json::{json, Value};
use std::{ffi::OsString, io::{self, Read, Write}, sync::LazyLock};

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("fleet ranking contract"));
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let contract = json!({"definitions":CONTRACT["definitions"],"$ref":"#/definitions/Request"});
    OwnedJsonSchemaValidator::compile(&contract.to_string()).expect("fleet ranking request")
});
static LIMIT: LazyLock<usize> = LazyLock::new(|| {
    let checkout: Value = serde_json::from_str(include_str!("../../../🔬️checkout-test/🧬️schema/🔣️.json")).expect("checkout policy");
    checkout["policy"]["limits"]["maximumCandidates"].as_u64().expect("checkout candidate limit") as usize
});

fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

fn maximum_bytes() -> usize { protocol()["maximumBytes"].as_u64().expect("fleet ranking input bound") as usize }

fn select(input: &[u8]) -> Option<Value> {
    let request = parse_bounded_buffer(std::str::from_utf8(input).ok()?,JsonBufferBounds::for_bytes(maximum_bytes()),&|| false).ok()?;
    REQUEST.validate_value(&request).ok()?;
    let capability = request["capability"].as_str()?;
    let minimum = request["headroomMegabytes"].as_f64().filter(|value|value.is_finite())?;
    let disk_heavy = request["diskHeavy"].as_bool() == Some(true);
    let roomy_minimum = protocol()["diskHeavyMinimumMegabytes"].as_f64().expect("disk-heavy minimum");
    let mut ranked = Vec::new();
    for row in request["ready"].as_array()? {
        if row["claimed"].as_bool() == Some(true) { continue; }
        if row["capabilities"].as_array().is_some_and(|capabilities|
            capabilities.iter().all(|value|value.as_str() != Some(capability))) { continue; }
        let headroom = row["headroomMegabytes"].as_f64();
        if headroom.is_some_and(|value| !value.is_finite() || value < minimum) { continue; }
        let roomy = disk_heavy && row["freeDiskMegabytes"].as_f64().is_some_and(|value| value.is_finite() && value >= roomy_minimum);
        ranked.push((row["origin"].as_str()?,roomy,row["loadPreferred"].as_bool()==Some(true),headroom.unwrap_or(0.)));
    }
    ranked.sort_by(|(left,left_roomy,left_preferred,left_headroom),(right,right_roomy,right_preferred,right_headroom)| {
        right_roomy.cmp(left_roomy)
            .then_with(||right_preferred.cmp(left_preferred))
            .then_with(||right_headroom.partial_cmp(left_headroom).expect("finite headroom"))
            .then_with(||left.encode_utf16().cmp(right.encode_utf16()))
    });
    let workers:Vec<_> = ranked.into_iter().take(*LIMIT).map(|(origin,_,_,_)|origin).collect();
    Some(json!({"version":protocol()["version"],"workers":workers}))
}

/// 🚪️ Answers a fleet ranking request without opening a session or claiming a worker.
pub(super) fn try_run(args:&[OsString]) -> Option<i32> {
    let [argument] = args else { return None };
    if argument != protocol()["argument"].as_str()? { return None; }
    let mut input = Vec::new();
    if io::stdin().lock().take(maximum_bytes() as u64 + 1).read_to_end(&mut input).is_err() || input.len()>maximum_bytes() {
        return Some(2);
    }
    let Some(result)=select(&input) else { return Some(2) };
    Some(if writeln!(io::stdout().lock(),"{result}").is_ok(){0}else{1})
}

#[cfg(test)]
#[test]
fn ranked_workers_match_neutral_placement_cases() {
    let cases: Value = serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let mut request=json!({"version":1,"capability":row["capability"],"headroomMegabytes":row["headroomMegabytes"],"ready":row["ready"]});
        if row["diskHeavy"].as_bool()==Some(true) { request["diskHeavy"]=json!(true); }
        let decision=select(request.to_string().as_bytes());
        assert_eq!(decision,Some(json!({"version":1,"workers":row["expected"]})),"{}",row["id"]);
    }
    assert!(select(br#"{"version":1,"version":1,"capability":"go","headroomMegabytes":0,"ready":[]}"#).is_none());
}
