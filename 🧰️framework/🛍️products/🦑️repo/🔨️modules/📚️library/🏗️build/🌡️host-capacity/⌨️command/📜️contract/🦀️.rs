//! 📜️ The capacity contract of the checkout a native run is bound to: the policy is read from that checkout at run time, the compiled schema only fixes the ledger contract.
//! @see ../../🧬️schema/🔣️.json

use super::host_capacity;
use crate::{lease_status::snapshot,version};
use semio_framework_capacity_run_admission::GatePolicy;
use serde_json::Value;
use std::{path::Path,sync::{Arc,LazyLock}};

const POLICY_SOURCE:&str=include_str!("../../../🔣️policy.json");
const POLICY_PATH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const SCHEMA_PATH:&str="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json";

static COMPILED:LazyLock<Option<Value>>=LazyLock::new(||host_capacity::schema_contract(&host_capacity::SCHEMA));
static EMBEDDED:LazyLock<Arc<Value>>=LazyLock::new(||Arc::new(merged(&serde_json::from_str::<Value>(POLICY_SOURCE).expect("authored build policy")).expect("authored host capacity policy")));

/// 🧗️ The host capacity policy of a build policy document: its `hostCapacity` section, which carries the priority ladder rules (`memory.serving`, `wait.heavyBasisPoints`, `wait.classPreempt`) itself.
/// @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts `readHostCapacityPolicyV1`
pub(crate) fn merged(document:&Value)->Option<Value>{document.get("hostCapacity").cloned()}

fn kind(value:&Value)->u8{match value{Value::Null=>0,Value::Bool(_)=>1,Value::Number(_)=>2,Value::String(_)=>3,Value::Array(_)=>4,Value::Object(_)=>5}}

/// 🔬️ Whether the checkout policy has every key of the compiled policy with the same kind of value; values and extra keys are free.
pub(crate) fn conforms(compiled:&Value,checkout:&Value)->bool{
    kind(compiled)==kind(checkout) && compiled.as_object().is_none_or(|keys|keys.iter().all(|(name,value)|checkout.get(name).is_some_and(|found|conforms(value,found))))
}

#[allow(dead_code)]
#[path="../../../⌨️command/🛂️admission/🤝️compatibility/🦀️.rs"]
mod compatibility;

/// 🔏 Whether the schema carries the ledger contract the binary was compiled with; prose edits and additive optional properties (a new optional policy knob) do not count, a changed behavioural fact does.
/// @see ../../🧬️schema/🔣️.json `x-contract`
pub(crate) fn schema_holds(schema:&Value)->bool{
    COMPILED.as_ref().zip(host_capacity::schema_contract(schema)).is_some_and(|(known,now)|compatibility::compatible_with(compatibility::policy(),known,&now))
}

fn admitted(policy:&Value)->bool{GatePolicy::from_document(policy.clone()).is_ok()}

/// 📐️ The validated host capacity policy of `root`; `None` when its schema changed the ledger contract or the policy no longer fits the compiled readers.
pub(crate) fn of(root:&Path)->Option<Arc<Value>>{
    if !snapshot::matches_document(&root.join(SCHEMA_PATH),host_capacity::SCHEMA_SOURCE.as_bytes(),schema_holds){return None;}
    let policy=merged(&snapshot::document(&root.join(POLICY_PATH))?)?;
    let policy=&policy;
    if *policy==**EMBEDDED{return Some(EMBEDDED.clone());}
    (conforms(&EMBEDDED,policy)&&admitted(policy)).then(||Arc::new(policy.clone()))
}

/// 🛟️ The policy a call is served with: the checkout's when this binary reads its contract, else the one it embeds (its sealed copy), so a contract change never stops a call while the reinstall runs in the background.
pub(crate) fn served(root:&Path)->Option<Arc<Value>>{Some(of(root).unwrap_or_else(||EMBEDDED.clone()))}

/// 🩹 Whether the checkout's contract is one this binary does not read, which an install of the matching repo cures.
pub(crate) fn stale(root:&Path)->bool{of(root).is_none()}

pub(crate) fn definitive_mismatch(root:&Path)->bool{
    semio_framework_capacity_run_admission::stable_contract_mismatch(&root.join(SCHEMA_PATH),&root.join(POLICY_PATH),|schema,policy|{
        !schema_holds(schema)||merged(policy).is_none_or(|policy|!conforms(&EMBEDDED,&policy)||!admitted(&policy))
    })
}

/// 📦️ The policy this binary was built with: the memory facts every launch can grow a grant by when no checkout policy is readable (an unpaired root, a snapshot, a checkout whose policy this binary does not admit yet).
pub fn embedded()->Arc<Value>{EMBEDDED.clone()}

/// 🧭️ The policy of the checkout the process is bound to.
pub fn bound()->Option<Arc<Value>>{
    let start=version::start_directory(&|name|std::env::var(name).ok()).ok()?;
    of(version::paired_root(&start).ok()??)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[test]
fn the_embedded_policy_carries_the_ladder_rules_of_the_shipped_policy(){
    let shipped:Value=serde_json::from_str(POLICY_SOURCE).unwrap();
    assert_eq!(EMBEDDED["wait"]["classPreempt"],shipped["hostCapacity"]["wait"]["classPreempt"]);
    assert!(EMBEDDED["memory"]["serving"]["keepMegabytes"].as_u64().is_some_and(|megabytes|megabytes>0));
    assert!(admitted(&EMBEDDED));
}
