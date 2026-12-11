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
static EMBEDDED:LazyLock<Arc<Value>>=LazyLock::new(||Arc::new(serde_json::from_str::<Value>(POLICY_SOURCE).expect("authored build policy")["hostCapacity"].clone()));

fn kind(value:&Value)->u8{match value{Value::Null=>0,Value::Bool(_)=>1,Value::Number(_)=>2,Value::String(_)=>3,Value::Array(_)=>4,Value::Object(_)=>5}}

/// 🔬️ Whether the checkout policy has every key of the compiled policy with the same kind of value; values and extra keys are free.
pub(crate) fn conforms(compiled:&Value,checkout:&Value)->bool{
    kind(compiled)==kind(checkout) && compiled.as_object().is_none_or(|keys|keys.iter().all(|(name,value)|checkout.get(name).is_some_and(|found|conforms(value,found))))
}

/// 🔏 Whether the schema carries the ledger contract the binary was compiled with; prose edits do not count.
/// @see ../../🧬️schema/🔣️.json `x-contract`
pub(crate) fn schema_holds(schema:&Value)->bool{
    COMPILED.is_some() && host_capacity::schema_contract(schema)==*COMPILED
}

fn admitted(policy:&Value)->bool{GatePolicy::from_document(policy.clone()).is_ok()}

/// 📐️ The validated host capacity policy of `root`; `None` when its schema changed the ledger contract or the policy no longer fits the compiled readers.
pub(crate) fn of(root:&Path)->Option<Arc<Value>>{
    if !snapshot::matches_document(&root.join(SCHEMA_PATH),host_capacity::SCHEMA_SOURCE.as_bytes(),schema_holds){return None;}
    let policy=snapshot::document(&root.join(POLICY_PATH))?;
    let policy=policy.get("hostCapacity")?;
    if *policy==**EMBEDDED{return Some(EMBEDDED.clone());}
    (conforms(&EMBEDDED,policy)&&admitted(policy)).then(||Arc::new(policy.clone()))
}

/// 🛟️ The policy a call is served with: the checkout's when this binary reads its contract, else the one it embeds (its sealed copy), so a contract change never stops a call while the reinstall runs in the background.
pub(crate) fn served(root:&Path)->Option<Arc<Value>>{Some(of(root).unwrap_or_else(||EMBEDDED.clone()))}

/// 🩹 Whether the checkout's contract is one this binary does not read, which an install of the matching repo cures.
pub(crate) fn stale(root:&Path)->bool{of(root).is_none()}

fn document(path:&Path)->Option<Value>{snapshot::document(path)}

/// 🧭️ The declared contract parts of `schema` (`/x-contract` when the declaration itself moved) that differ from the compiled ones, in the order the compiled declaration lists them.
pub(crate) fn drift(schema:&Value)->Vec<String>{
    let compiled=COMPILED.as_ref().and_then(|found|found["parts"].as_object());
    let found=host_capacity::schema_contract(schema);
    let parts=found.as_ref().and_then(|found|found["parts"].as_object());
    let (Some(compiled),Some(parts))=(compiled,parts) else{return vec!["/x-contract".into()]};
    let moved=found.as_ref().is_some_and(|found|COMPILED.as_ref().is_some_and(|ours|found["x-contract"]!=ours["x-contract"]));
    moved.then(||"/x-contract".to_owned()).into_iter().chain(compiled.iter().filter(|(pointer,part)|parts.get(*pointer)!=Some(*part)).map(|(pointer,_)|pointer.clone())).collect()
}

/// 📣️ The refusal text of a definitive mismatch: the root, the drifted parts and the command that builds a binary for that contract.
pub(crate) fn mismatch_notice(root:&Path)->String{
    let parts=document(&root.join(SCHEMA_PATH)).map(|schema|drift(&schema).join(", ")).filter(|parts|!parts.is_empty()).unwrap_or_else(||"/policy hostCapacity".into());
    format!("capacity contract changed ({parts} in {root}); run `repo run repo-mcp:install` from that checkout\nKapazitätsvertrag geändert ({parts} in {root}); `repo run repo-mcp:install` aus diesem Checkout ausführen",root=root.display())
}

pub(crate) fn definitive_mismatch(root:&Path)->bool{
    semio_framework_capacity_run_admission::stable_contract_mismatch(&root.join(SCHEMA_PATH),&root.join(POLICY_PATH),|schema,policy|{
        !schema_holds(schema)||policy.get("hostCapacity").is_none_or(|policy|!conforms(&EMBEDDED,policy)||!admitted(policy))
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
