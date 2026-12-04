//! 📏️ Deterministic host admission against the shared policy and roster contract.

use serde_json::{json, Value};
use std::sync::LazyLock;

#[path = "💳️charge/🦀️.rs"]
mod charge;
#[path = "🎫️queue/🦀️.rs"]
mod queue;
#[path = "🤲️lend/🦀️.rs"]
mod lend;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("host capacity contract"));
fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

type Number = f64;

trait Field {
    fn number(&self, field: &str) -> Number;
    fn optional(&self, field: &str) -> Option<Number>;
    fn text(&self, field: &str) -> &str;
    fn named(&self, field: &str) -> Option<&str>;
    fn yes(&self, field: &str) -> bool;
    fn has(&self, field: &str) -> bool;
}

impl Field for Value {
    fn number(&self, field: &str) -> Number { self.optional(field).unwrap_or_default() }
    fn optional(&self, field: &str) -> Option<Number> { self[field].as_f64() }
    fn text(&self, field: &str) -> &str { self.named(field).unwrap_or_default() }
    fn named(&self, field: &str) -> Option<&str> { self[field].as_str() }
    fn yes(&self, field: &str) -> bool { self[field] == true }
    fn has(&self, field: &str) -> bool { self.get(field).is_some() }
}

fn fraction(amount: Number, basis: Number) -> Number { amount * basis / 10_000. }
fn age(grant: &Value, now: Number) -> Number { now - grant.optional("resumedAtMs").unwrap_or(grant.number("admittedAtMs")) }
fn observed(grant: &Value) -> Number { grant.number("observedMegabytes") }
fn reserved(grant: &Value) -> Number { grant.number("reservedMegabytes") }
fn conflict(host:&Value, policy:&Value) -> Option<&'static str> {
    if host.text("pressure") == "warn" { return Some("pressure-warn"); }
    if host.optional("openFiles").zip(host.optional("openFilesMaximum")).is_some_and(|(used,total)| used>fraction(total,policy["files"].number("ceilingBasisPoints"))) {return Some("files");}
    if host.optional("attachedImages").is_some_and(|used|used>=policy["attaches"].number("maximum")) {return Some("attaches");}
    None
}

fn hard(host:&Value, policy:&Value) -> Option<&'static str> {
    if host.text("pressure")=="critical" {return Some("pressure-critical");}
    let rate=host.optional("swapOutMegabytesPerSecond")?;
    let total=host.number("totalMegabytes");
    let rules=&policy["swap"];
    let crowded=host.optional("swapUsedMegabytes").is_some_and(|used|used>fraction(total,rules.number("ceilingBasisPoints")));
    if crowded&&rate>=fraction(total,rules.number("activeBasisPointsPerSecond"))&&host.number("availableMegabytes")<fraction(total,rules.number("shortBasisPoints")) {
        Some("swap")
    }else if rate>fraction(total,rules.number("outBasisPointsPerSecond")){Some("swap-activity")}else{None}
}

/// 🧱️ The free-memory floor on this host, read from the authored policy.
pub fn floor(policy:&Value, total:Number)->Number{
    let memory=&policy["memory"];
    total.min(fraction(total,memory.number("floorBasisPoints")).floor().min(memory.number("floorMaximumMegabytes")).max(memory.number("floorMinimumMegabytes")))
}

/// 🪪️ Returns the decision with the host's measured unmanaged memory folded into the reported sample.
pub fn with_unmanaged(host:&Value,ledger:&[Value],foreign:Number)->Value{
    let used=host.number("totalMegabytes")-host.number("availableMegabytes");
    let managed: Number=ledger.iter().filter(|grant|!grant.has("lentSinceMs"))
        .map(|grant|grant.optional("observedMegabytes").unwrap_or_else(||reserved(grant))).sum();
    let mut host=host.clone();
    host["unmanagedMegabytes"]=json!((used-managed).max(0.).max(foreign));
    host
}

/// 🔦️ Reports a grant whose idle accounting differs from its original reservation.
pub(crate) fn idle_report(policy:&Value,grant:&Value,now:u64)->Option<Value>{
    let now=now as f64;
    let memory=&policy["memory"];
    charge::idle(memory,grant,now)?;
    let charged=charge::Charge{memory,share:0.,now}.committed(grant);
    let idle=now-grant.optional("lowSinceMs")?;
    let orphaned=grant.optional("childlessSinceMs").is_some_and(|at|now-at>=memory["idle"].number("childlessAfterMilliseconds"));
    Some(json!({"kind":if orphaned{"orphaned"}else{"idle"},"idleMilliseconds":idle as u64,"chargedMegabytes":charged as u64}))
}

/// 🧮️ Applies the complete deterministic admission policy to a host sample and roster.
pub fn evaluate(policy:&Value, host:&Value, ledger:&[Value], waiters:&[Value], now:Number, cancelled:&dyn Fn()->bool) -> Option<Value> {
    let mut observation=lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
    integral_numbers(&mut observation);
    Some(observation)
}

fn integral_numbers(value:&mut Value){
    match value{
        Value::Array(values)=>values.iter_mut().for_each(integral_numbers),
        Value::Object(values)=>values.values_mut().for_each(integral_numbers),
        Value::Number(number) if number.is_f64()=>{
            if let Some(value)=number.as_f64().filter(|value|value.abs()<9_007_199_254_740_992.&&value.fract()==0.){
                *number=(value as i64).into();
            }
        }
        _=>{},
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔑️exclusive-key/🦀️.rs"]
mod exclusive_key_tests;

#[cfg(test)]
mod idle_report_tests {
    use super::*;

    #[test]
    fn reports_the_same_charge_as_admission_for_idle_grants() {
        let policy:Value=serde_json::from_str(include_str!("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
        let policy=&policy["hostCapacity"];
        let fixture:Value=serde_json::from_str(include_str!("../🧪️tests/💤️idle-grant/🔣️report.json")).unwrap();
        let now=fixture["nowMs"].as_u64().unwrap();
        let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":16384,"availableMegabytes":16384,"unmanagedMegabytes":2048,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":8000,"openFilesMaximum":245760,"attachedImages":10});
        let empty=evaluate(policy,&host,&[],&[],now as f64,&||false).unwrap();
        assert_eq!(empty["binding"],"budget");
        for row in fixture["cases"].as_array().unwrap(){
            let grant=&row["grant"];
            let result=evaluate(policy,&host,&[grant.clone()],&[],now as f64,&||false).unwrap();
            assert_eq!(result["binding"],"budget","{}",row["name"]);
            let committed=empty["headroomMegabytes"].as_i64().unwrap()-result["headroomMegabytes"].as_i64().unwrap();
            assert_eq!(committed,row["expected"].as_i64().unwrap(),"{}",row["name"]);
            assert_eq!(idle_report(policy,grant,now).unwrap()["chargedMegabytes"],row["expected"],"{}",row["name"]);
        }
    }
}
