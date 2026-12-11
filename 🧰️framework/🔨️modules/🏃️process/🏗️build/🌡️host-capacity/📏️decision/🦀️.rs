//! 📏️ Deterministic host admission against the shared policy and roster contract.

use serde_json::json;
pub use serde_json::Value;
use std::sync::LazyLock;

#[path = "💳️charge/🦀️.rs"]
mod charge;
#[path = "👁️observation/🦀️.rs"]
mod observation;
#[path = "🎫️queue/🦀️.rs"]
mod queue;
#[path = "🤲️lend/🦀️.rs"]
mod lend;
#[path = "🛤️light-lane/🦀️.rs"]
mod light_lane;
#[path = "🌱️grow/🦀️.rs"]
pub mod grow;
#[path = "🧾️blockers/🦀️.rs"]
mod blockers;
#[path = "⏳️eta/🦀️.rs"]
mod eta;
#[path = "🪙️job-tokens/🦀️.rs"]
mod job_tokens;

pub use blockers::{blockers,Blocker};
pub use eta::wait_reports;
pub use job_tokens::job_tokens;

pub use grow::{decide_growth, Growth, GrowthStep, GrowthWindow};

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

/// 🌋️ Determines whether an observed run is under pressure and cannot teach its class.
pub fn under_pressure(policy:&Value,host:&Value)->bool { host.text("pressure")!="normal" || hard(host,policy).is_some() }

/// 🌡️ Names the soft host condition that lets a lone request through after its wait: pressure warning, open files or attached images.
pub fn soft_reason(policy:&Value,host:&Value)->Option<&'static str>{conflict(host,policy)}

/// 🧱️ The free-memory floor on this host, read from the authored policy.
pub fn floor(policy:&Value, total:Number)->Number{
    let memory=&policy["memory"];
    total.min(fraction(total,memory.number("floorBasisPoints")).floor().min(memory.number("floorMaximumMegabytes")).max(memory.number("floorMinimumMegabytes")))
}

/// 🧮️ The sample as admission reads it, never more generous than the memory warden: it takes back the memory the sampler credited as available for the compressor's pages beyond what `memory.pressureCharge.compressedBasisPoints` allows, and counts the share `swapBasisPoints` of the swap in use above `swapToleratedBasisPoints` of the physical memory as occupied. The taken megabytes lower the available memory (never below 0) and raise the unmanaged memory alike; unchanged without the policy rule.
/// @see ./🟦️.ts (`admissionHostV1`)
pub fn admission_host(policy:&Value,host:&Value)->Value{
    let memory=&policy["memory"];
    let Some(rules)=memory.get("pressureCharge") else{return host.clone()};
    let compressed=host.number("compressedMegabytes");
    let credited=memory.optional("compressedReclaimBasisPoints").filter(|_|host.text("pressure")=="normal").map_or(0.,|basis|(compressed*basis/10_000.).floor());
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

/// 🪪️ Returns the decision with the host's measured unmanaged memory folded into the reported sample: the kernel's available memory is the one source, the warden's foreign footprint is a guard signal and never subtracted again.
pub fn with_unmanaged(host:&Value,ledger:&[Value])->Value{
    let used=host.number("totalMegabytes")-host.number("availableMegabytes");
    let managed=observation::total(ledger.iter().filter(|grant|!grant.has("lentSinceMs")),reserved);
    let mut host=host.clone();
    host["unmanagedMegabytes"]=json!((used-managed).max(0.));
    host
}

/// 🔦️ Reports a grant whose idle accounting differs from its original reservation.
pub fn idle_report(policy:&Value,grant:&Value,now:u64)->Option<Value>{
    let now=now as f64;
    let memory=&policy["memory"];
    charge::idle(memory,grant,now)?;
    let charged=charge::Charge{memory,share:0.,now}.committed(grant);
    let idle=now-grant.optional("lowSinceMs")?;
    let orphaned=grant.optional("childlessSinceMs").is_some_and(|at|now-at>=memory["idle"].number("childlessAfterMilliseconds"));
    Some(json!({"kind":if orphaned{"orphaned"}else{"idle"},"idleMilliseconds":idle as u64,"chargedMegabytes":charged as u64}))
}

/// ♻️ Whether the ledger may take a grant back and why: `dead` when its holder process is gone, `idle` when it is an orphaned grant (no job and no compiler under it) that holds at most `memory.idle.keepMegabytes`; a resident service never is.
/// @see ./🟦️.ts (`reclaimHostGrantV1`)
pub fn reclaim(policy:&Value,grant:&Value,now:u64,holder_alive:bool)->Option<&'static str>{
    if !holder_alive{return Some("dead");}
    let keep=policy["memory"].get("idle")?.number("keepMegabytes");
    let orphaned=idle_report(policy,grant,now).is_some_and(|report|report["kind"]=="orphaned");
    (orphaned&&grant.text("operation")!="interactive-service"&&grant.optional("observedMegabytes").is_some_and(|used|used<=keep)).then_some("idle")
}

/// 💳️ The memory a grant commits against the admission budget under one memory policy.
pub fn committed_megabytes(memory:&Value,share:Number,grant:&Value,now:Number)->Number{charge::Charge{memory,share,now}.committed(grant)}

/// 💳️ The reservation of a grant that it does not yet hold, given what it holds now.
pub fn unrealized_megabytes(memory:&Value,share:Number,grant:&Value,held:Number,now:Number)->Number{charge::Charge{memory,share,now}.unrealized(grant,held)}

/// 🪆️ The grants the machine budget charges: a grant that draws its reservation from the grant of an ancestor (`nestedIn`) is part of that grant and charges nothing of its own.
fn charged(ledger:&[Value])->Vec<Value>{ledger.iter().filter(|grant|grant.get("nestedIn").is_none()).cloned().collect()}

/// 🛠️ The install class: the waiters of the single-flight rebuild of the repo binary (`request.install`) get the priority `top`; the queue lets them count the reserved-but-unobserved memory as reclaimable. Mirrors `hostInstallTopV1`.
/// @see ./🟦️.ts (`hostInstallTopV1`)
pub fn install_top(waiters:&[Value])->Vec<Value>{
    waiters.iter().map(|waiter|{
        let mut row=waiter.clone();
        if row["request"].yes("install")&&row["request"].text("priority")!="lent"{row["request"]["priority"]=json!("top");}
        row
    }).collect()
}

/// 🧮️ Applies the complete deterministic admission policy to a host sample and roster.
pub fn evaluate(policy:&Value, host:&Value, ledger:&[Value], asked:&[Value], now:Number, cancelled:&dyn Fn()->bool) -> Option<Value> {
    let waiters=&install_top(asked)[..];
    let charged=charged(ledger);
    let mut observation=match light_lane::light_lane(policy,host,&charged,waiters){
        None=>lend::evaluate(policy,host,&charged,waiters,now,cancelled)?,
        Some((mut decisions,heavy,rest))=>{
            let started:Vec<Value>=decisions.iter().map(|row|json!({"id":row["id"],"operation":"command","jobs":row["jobs"],"cpu":1,"reservedMegabytes":row["reservedMegabytes"],"admittedAtMs":now,"observedMegabytes":row["reservedMegabytes"],"pid":0,"startMs":0,"bootAtMs":0})).collect();
            let with_lane:Vec<Value>=charged.iter().cloned().chain(started).collect();
            let mut observation=lend::evaluate(policy,&heavy,&with_lane,&rest,now,cancelled)?;
            decisions.append(observation["decisions"].as_array_mut()?);
            observation["decisions"]=json!(decisions);
            observation
        }
    };
    integral_numbers(&mut observation);
    Some(observation)
}

/// 🧱️ The physical ledger: a quiet forecast grant holds its whole reservation like any retained grant, so the idle shrink that only the loaned view applies to it does not free memory here.
fn physical(ledger:&[Value])->Vec<Value>{
    charged(ledger).into_iter().map(|mut grant|{
        if grant.yes("quiet"){
            if let Some(row)=grant.as_object_mut(){row.remove("quiet");row.insert("retainReservation".into(),Value::Bool(true));}
        }
        grant
    }).collect()
}

/// 🧮️ Confirms which requests fit before an owner applies a loan to the ledger.
pub fn evaluate_unloaned(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,cancelled:&dyn Fn()->bool)->Option<Value>{
    let mut observation=queue::decide(policy,host,&physical(ledger),waiters,now,cancelled)?;
    integral_numbers(&mut observation);
    Some(observation)
}

/// 🧮 Evaluates a separately paid graph owner without lending another reservation's spare balance.
pub fn evaluate_paid_graph(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,
    cancelled:&dyn Fn()->bool,
)->Option<Value>{
    let mut observation=queue::decide_with_plan_loans(policy,host,&charged(ledger),waiters,now,cancelled,false)?;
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
