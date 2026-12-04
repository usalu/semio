//! 📤️ Selects the authored worker-report definitions and messages for the native renderer.

use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// 📜️ Generates the closed report wire and text catalogue for the native package.
pub fn main() {
    println!("cargo:rerun-if-changed=../../../🧬️schema/🔣️.json");
    println!("cargo:rerun-if-changed=../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json");
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("fleet report schema");
    let definitions = &schema["definitions"];
    let samples: Value = serde_json::from_str(include_str!("../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json")).expect("fleet key sample schema");
    let policy = &definitions["Policy"]["const"];
    let names = ["NativeWorkerReportRequest","WorkersFact","WorkerRow","WorkerDisk","WorkerCollect","WorkerMemory"];
    let request: Map<_,_> = names.into_iter().map(|name|(name.to_owned(),definitions[name].clone())).collect();
    let messages: Map<_,_> = definitions["Messages"]["const"].as_object().expect("fleet messages").iter()
        .filter(|(key,_)| key.as_str()=="workers" || key.starts_with("workers.") || matches!(key.as_str(),"unit.s"|"unit.min"|"unit.h"))
        .map(|(key,value)|(key.clone(),value.clone())).collect();
    let projection = json!({
        "readTimeoutMilliseconds":policy["readers"]["timeoutMilliseconds"],
        "limits":definitions["NativeWorkerReportPolicy"]["const"],
        "findings":{
            "workerMemoryStaleSeconds":policy["findings"]["workerMemoryStaleSeconds"],
            "workerDiskStaleSeconds":policy["findings"]["workerDiskStaleSeconds"],
        },
        "messages":messages,
        "keySamples":{
            "limits":definitions["NativeKeySamplePolicy"]["const"],
            "maximumBytes":samples["definitions"]["KeySampleReadPolicy"]["const"]["maximumBytes"],
            "request":definitions["NativeKeySampleRequest"],
            "sample":samples["definitions"]["KeySamples"],
        },
        "request":{"$ref":"#/definitions/NativeWorkerReportRequest","definitions":request}
    });
    let directory = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    std::fs::write(directory.join("worker-report.json"),projection.to_string()).expect("write selected worker report contract");
}
