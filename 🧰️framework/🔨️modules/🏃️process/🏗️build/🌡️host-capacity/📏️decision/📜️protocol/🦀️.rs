//! 📜️ The host-capacity protocol and the field reading every capacity decision shares: the embedded contract, its protocol constants, the typed reading of a grant, host or request row, the memory floor, the admission view of a host sample and the ledger observation.

use serde_json::json;
pub use serde_json::Value;
use std::sync::LazyLock;

#[path = "../👁️observation/🦀️.rs"]
pub mod observation;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("host capacity contract"));
pub fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

pub type Number = f64;

pub trait Field {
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

pub fn fraction(amount: Number, basis: Number) -> Number { amount * basis / 10_000. }
pub fn age(grant: &Value, now: Number) -> Number { now - grant.optional("resumedAtMs").unwrap_or(grant.number("admittedAtMs")) }
pub fn observed(grant: &Value) -> Number { grant.number("observedMegabytes") }
pub fn reserved(grant: &Value) -> Number { grant.number("reservedMegabytes") }
pub fn conflict(host:&Value, policy:&Value) -> Option<&'static str> {
    if host.text("pressure") == "warn" { return Some("pressure-warn"); }
    if host.optional("openFiles").zip(host.optional("openFilesMaximum")).is_some_and(|(used,total)| used>fraction(total,policy["files"].number("ceilingBasisPoints"))) {return Some("files");}
    if host.optional("attachedImages").is_some_and(|used|used>=policy["attaches"].number("maximum")) {return Some("attaches");}
    None
}

pub fn hard(host:&Value, policy:&Value) -> Option<&'static str> {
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

/// 🧮️ The sample as admission reads it, never more generous than the memory warden: it takes back the memory the sampler credited as available for compressor pages (it credits none on darwin) beyond `memory.pressureCharge.compressedBasisPoints`, and counts the share `swapBasisPoints` of swap in use above `swapToleratedBasisPoints` of physical memory as occupied. The taken megabytes lower the available memory (never below 0) and raise the unmanaged memory; unchanged without the rule.
/// @see ../🟦️.ts (`admissionHostV1`)
pub fn admission_host(policy:&Value,host:&Value)->Value{
    let memory=&policy["memory"];
    let Some(rules)=memory.get("pressureCharge") else{return host.clone()};
    let compressed=host.number("compressedMegabytes");
    let credited=memory.optional("compressedReclaimBasisPoints").filter(|_|host.text("pressure")=="normal"&&host.text("platform")!="darwin").map_or(0.,|basis|(compressed*basis/10_000.).floor());
    let allowed=(compressed*(10_000.-rules.number("compressedBasisPoints"))/10_000.).floor();
    let swapped=((host.number("swapUsedMegabytes")-fraction(host.number("totalMegabytes"),rules.number("swapToleratedBasisPoints")).floor()).max(0.)*rules.number("swapBasisPoints")/10_000.).floor();
    let ceiling=rules.optional("maximumBasisPoints").map_or(f64::INFINITY,|basis|fraction(host.number("totalMegabytes"),basis).floor());
    let taken=host.number("availableMegabytes").min((credited-allowed).max(0.)+swapped).min(ceiling);
    let mut host=host.clone();
    if taken>0. {
        host["availableMegabytes"]=json!(host.number("availableMegabytes")-taken);
        if host.has("unmanagedMegabytes") {host["unmanagedMegabytes"]=json!(host.number("unmanagedMegabytes")+taken);}
    }
    host
}
