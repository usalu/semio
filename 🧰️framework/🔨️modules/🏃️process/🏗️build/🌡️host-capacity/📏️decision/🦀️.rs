//! 📏️ Deterministic host admission against the shared policy and roster contract.

use serde_json::json;
pub use serde_json::Value;
use std::sync::LazyLock;

#[path = "💳️charge/🦀️.rs"]
mod charge;
#[path = "🧗️ladder/🦀️.rs"]
mod ladder;
#[path = "👁️observation/🦀️.rs"]
mod observation;
#[path = "🎫️queue/🦀️.rs"]
mod queue;
#[path = "🤲️lend/🦀️.rs"]
mod lend;
#[path = "🛤️light-lane/🦀️.rs"]
mod light_lane;
#[path = "../🪂️horizon/🦀️.rs"]
mod horizon;
#[path = "🌱️grow/🦀️.rs"]
pub mod grow;
#[path = "🧾️blockers/🦀️.rs"]
mod blockers;
#[cfg(test)]
#[path = "🧾️blockers/🧪️tests/🦀️.rs"]
mod blocker_tests;
#[path = "⏳️eta/🦀️.rs"]
mod eta;
#[path = "🪙️job-tokens/🦀️.rs"]
mod job_tokens;

pub use blockers::{blockers,Blocker};
pub use eta::wait_reports;

/// 🚦️ The format a writer writes a grant in: the installed reader's `grantFormat` from the sealed manifest, never above `source` and never below `oldest`; an unusable manifest means `oldest`.
/// @see ../🧪️tests/🚦️format-rollout/🦀️.rs
pub fn grant_write_format(source: u64, oldest: u64, manifest: &Value) -> u64 {
    let installed = manifest.get("grantFormat").and_then(Value::as_u64).filter(|format| *format >= oldest).unwrap_or(oldest);
    source.min(installed)
}
pub use job_tokens::{job_cpu_ceiling, job_tokens};

pub use ladder::{heavy_waiter, ladder_class, plan_class_preemption, resume_class_pause, serving_megabytes, victim_rank};
pub use grow::{decide_growth, Growth, GrowthStep, GrowthWindow};

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🗜️runtime/🔣️.json")).expect("host capacity contract"));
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

/// 🌡️ Names the soft host condition that lets a lone request through after its wait: pressure warning or open files.
pub fn soft_reason(policy:&Value,host:&Value)->Option<&'static str>{conflict(host,policy)}

#[cfg(test)]
mod attached_image_tests {
    use super::*;

    #[test]
    fn shared_attached_image_limit() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/💿️leaked-images/🔣️.json")).unwrap();
        let policy = json!({"files":{"ceilingBasisPoints":9000},"attaches":{"maximum":32}});
        for case in cases.as_array().unwrap() {
            let host = json!({"pressure":"normal","openFiles":null,"openFilesMaximum":null,"attachedImages":case["attachedImages"]});
            assert_eq!(soft_reason(&policy, &host), case["reason"].as_str(), "{}", case["name"]);
        }
    }
}

/// 🧱️ The free-memory floor on this host, read from the authored policy.
pub fn floor(policy:&Value, total:Number)->Number{
    let memory=&policy["memory"];
    total.min(fraction(total,memory.number("floorBasisPoints")).floor().min(memory.number("floorMaximumMegabytes")).max(memory.number("floorMinimumMegabytes")))
}

/// 🗜️ The memory the compressor and the swap hold together (megabytes, whole): the one measure of the backing-store pressure the gate and the memory warden both read. Mirrors `hostBackingPressureMegabytesV1`.
/// @see ./🟦️.ts (`hostBackingPressureMegabytesV1`)
pub fn backing_pressure(host:&Value)->Number{
    host.optional("compressedMegabytes").unwrap_or(0.).round()+host.optional("swapUsedMegabytes").unwrap_or(0.).round()
}

/// 🧮️ The sample as admission reads it, never more generous than the memory warden: it takes back the memory the sampler credited as available for compressor pages (it credits none on darwin) beyond `memory.pressureCharge.compressedBasisPoints`, and counts the share `swapBasisPoints` of swap in use above `swapToleratedBasisPoints` of physical memory as occupied. The taken megabytes lower the available memory (never below 0) and raise the unmanaged memory; unchanged without the rule.
/// @see ./🟦️.ts (`admissionHostV1`)
pub fn admission_host(policy:&Value,host:&Value)->Value{
    let memory=&policy["memory"];
    let Some(rules)=memory.get("pressureCharge") else{return host.clone()};
    let compressed=host.number("compressedMegabytes");
    let credited=memory.optional("compressedReclaimBasisPoints").filter(|_|host.text("pressure")=="normal"&&host.text("platform")!="darwin").map_or(0.,|basis|(compressed*basis/10_000.).floor());
    let allowed=(compressed*(10_000.-rules.number("compressedBasisPoints"))/10_000.).floor();
    let swapped=match rules.optional("backingBasisPoints"){Some(basis)=>(backing_pressure(host)-fraction(host.number("totalMegabytes"),basis).floor()).max(0.),None=>((host.number("swapUsedMegabytes")-fraction(host.number("totalMegabytes"),rules.number("swapToleratedBasisPoints")).floor()).max(0.)*rules.number("swapBasisPoints")/10_000.).floor()};
    let ceiling=rules.optional("maximumBasisPoints").map_or(f64::INFINITY,|basis|fraction(host.number("totalMegabytes"),basis).floor());
    let taken=host.number("availableMegabytes").min((credited-allowed).max(0.)+swapped).min(ceiling);
    let mut host=host.clone();
    if taken>0. {
        host["availableMegabytes"]=json!(host.number("availableMegabytes")-taken);
        if host.has("unmanagedMegabytes") {host["unmanagedMegabytes"]=json!(host.number("unmanagedMegabytes")+taken);}
    }
    integral_numbers(&mut host);
    host
}

/// 🧾️ The deductions between the sampled available memory and the spare memory besides the floor: the megabytes the light lane keeps, then the pressure charge takes. Mirrors `hostSpareTermsV1`.
/// @see ./🟦️.ts (`hostSpareTermsV1`)
pub fn spare_terms(policy:&Value,host:&Value,ledger:&[Value])->(Number,Number){
    let laned=light_lane::light_lane(policy,host,&charged(ledger),&[]).map_or_else(||host.clone(),|(_,heavy,_)|heavy);
    (host.number("availableMegabytes")-laned.number("availableMegabytes"),laned.number("availableMegabytes")-admission_host(policy,&laned).number("availableMegabytes"))
}

/// 🪪️ Returns the decision with the host's measured unmanaged memory folded into the reported sample: the kernel's available memory is the one source, the warden's foreign footprint is only a guard signal.
pub fn with_unmanaged(host:&Value,ledger:&[Value])->Value{
    let used=host.number("totalMegabytes")-host.number("availableMegabytes");
    let managed=observation::total(ledger.iter().filter(|grant|!grant.has("lentSinceMs")),reserved);
    let mut host=host.clone();
    host["unmanagedMegabytes"]=json!((used-managed).max(0.));
    integral_numbers(&mut host);
    host
}

/// 🔦️ Reports a grant whose idle accounting differs from its original reservation.
pub fn idle_report(policy:&Value,grant:&Value,now:u64)->Option<Value>{
    let now=now as f64;
    let memory=&policy["memory"];
    charge::idle(memory,grant,now)?;
    let charged=charge::Charge{memory,share:0.,now}.committed(&charge::shed_unit_peaks(policy,vec![grant.clone()],&[],now)[0]);
    let idle=now-grant.optional("lowSinceMs")?;
    let orphaned=grant.optional("childlessSinceMs").is_some_and(|at|now-at>=memory["idle"].number("childlessAfterMilliseconds"));
    Some(json!({"kind":if orphaned{"orphaned"}else{"idle"},"idleMilliseconds":idle as u64,"chargedMegabytes":charged as u64}))
}

/// ⛓️ The wait-for cycles of the ledger: a growth of a live parent that waited `wait.deadlockMilliseconds`, beside the blocked grants (they book memory and wait for the lock of the parent) with what each is charged and observes; `[]` when no growth is stalled or no grant is blocked behind it. Mirrors `hostWaitForCyclesV1`.
/// @see ./🟦️.ts (`hostWaitForCyclesV1`)
pub fn wait_for_cycles(policy:&Value,ledger:&[Value],waiters:&[Value],now:u64)->Vec<Value>{
    let now=now as f64;
    let memory=&policy["memory"];
    lend::stalled_growths(policy,ledger,waiters,now).into_iter().filter_map(|(parent,id)|{
        let blocked:Vec<Value>=ledger.iter().filter(|grant|grant.text("id")!=parent&&lend::blocked(policy,grant,now)).map(|grant|json!({
            "id":grant["id"],"pid":grant["pid"],"operation":grant["operation"],"reservedMegabytes":grant["reservedMegabytes"],"observedMegabytes":grant["observedMegabytes"],
            "chargedMegabytes":charge::Charge{memory,share:0.,now}.committed(grant) as u64})).collect();
        if blocked.is_empty(){return None;}
        let waiter=waiters.iter().find(|row|row["request"].text("id")==id)?;
        let request=&waiter["request"];
        let need=request.optional("minimumMegabytes").unwrap_or_else(||request.number("fixedMegabytes")+request.number("minimumJobs")*request.number("perJobMegabytes"));
        let sum=|field:&str|blocked.iter().map(|grant|grant.number(field)).sum::<Number>() as u64;
        Some(json!({"waiter":id,"parent":parent,"waitedMilliseconds":(now-waiter.number("arrivedAtMs")) as u64,"needMegabytes":need as u64,
            "blockedChargedMegabytes":sum("chargedMegabytes"),"blockedObservedMegabytes":sum("observedMegabytes"),"blocked":blocked}))
    }).collect()
}

/// ♻️ Whether the ledger may take a grant back and why: `dead` when its holder process is gone, `idle` when it is an orphan (no job, no compiler under it) holding at most `memory.idle.keepMegabytes`; a resident service never is.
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

/// 🛠️ The install class: the waiters of the single-flight rebuild of the repo binary (`request.install`) get the priority `top` and may count reserved-but-unobserved memory as reclaimable. Mirrors `hostInstallTopV1`.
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
    evaluate_in(policy,host,ledger,asked,EvaluationContext{now,cancelled})
}

/// 🧾 Adds the charges of the original physical roster to the admission evaluation; an oversized roster is refused rather than truncated.
/// @see ./🧪️tests/physical-charges.json
pub fn evaluate_with_charges(policy:&Value,host:&Value,ledger:&[Value],asked:&[Value],now:Number,cancelled:&dyn Fn()->bool)->Option<Value>{
    let limit=CONTRACT["definitions"]["StatusReader"]["const"]["maximumRosterEntries"].as_u64()? as usize;
    if ledger.len()>limit||cancelled(){return None;}
    let mut observation=evaluate(policy,host,ledger,asked,now,cancelled)?;
    observation["grantCharges"]=queue::physical_charges(policy,host,ledger,now,cancelled)?;
    Some(observation)
}

#[derive(Clone,Copy)]
struct EvaluationContext<'a>{now:Number,cancelled:&'a dyn Fn()->bool}

fn evaluate_in(policy:&Value,host:&Value,ledger:&[Value],asked:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    let now=context.now;
    let waiters=&install_top(asked)[..];
    let charged=charge::shed_unit_peaks(policy,charged(ledger),waiters,now);
    let mut observation=match light_lane::light_lane(policy,host,&charged,waiters){
        None=>lend::evaluate(policy,host,&charged,waiters,context)?,
        Some((mut decisions,heavy,rest))=>{
            let started:Vec<Value>=decisions.iter().map(|row|json!({"id":row["id"],"operation":"command","jobs":row["jobs"],"cpu":1,"accountingBasis":"light-lane","reservedMegabytes":row["reservedMegabytes"],"admittedAtMs":now,"observedMegabytes":row["reservedMegabytes"],"pid":0,"startMs":0,"bootAtMs":0})).collect();
            let with_lane:Vec<Value>=charged.iter().cloned().chain(started).collect();
            let (parked,eligible):(Vec<Value>,Vec<Value>)=rest.into_iter().partition(|waiter|light_lane::parked(policy,&charged,waiter,now));
            let mut observation=lend::evaluate(policy,&heavy,&with_lane,&eligible,context)?;
            decisions.append(observation["decisions"].as_array_mut()?);
            decisions.extend(parked.iter().map(|waiter|json!({"id":waiter["request"]["id"],"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":"queue-order"})));
            observation["decisions"]=json!(decisions);
            let withheld=host.number("availableMegabytes")-heavy.number("availableMegabytes");
            if withheld>0 as Number{observation["laneMegabytes"]=json!(withheld);}
            let observation=light_lane::lend_lane(policy,host,&charged,waiters,&heavy,observation,context)?;
            light_lane::lend_lane_to_lent(policy,host,&charged,waiters,&heavy,observation,context)?
        }
    };
    integral_numbers(&mut observation);
    Some(observation)
}

/// 🧱️ One physical grant: a quiet forecast grant holds its whole reservation like any retained grant, so the idle shrink that only the loaned view applies to it does not free memory here.
fn physical_grant(mut grant:Value)->Value{
    if grant.yes("quiet"){if let Some(row)=grant.as_object_mut(){row.remove("quiet");row.insert("retainReservation".into(),Value::Bool(true));}}
    grant
}

/// 🧱️ The physical ledger: every root grant as [`physical_grant`] holds it.
fn physical(ledger:&[Value])->Vec<Value>{charged(ledger).into_iter().map(physical_grant).collect()}

/// 🧮️ Confirms which requests fit before an owner applies a loan to the ledger.
pub fn evaluate_unloaned(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,cancelled:&dyn Fn()->bool)->Option<Value>{
    let mut observation=queue::decide(policy,host,&physical(ledger),waiters,now,cancelled)?;
    integral_numbers(&mut observation);
    Some(observation)
}

/// 🔨️ Whether the host carries the whole reservation of a serving grant again: the grant is quoted as an upgrade to its whole reservation (`fixedMegabytes` = `reservedMegabytes`, the twin of `hostRebuildQuoteV1`) among the waiters and the decision must admit it; a holder that rebuilds asks it at each heartbeat.
/// @see ../🧪️tests/🔨️rebuild-wait/🔣️.json
pub fn rebuild_carries(policy:&Value,host:&Value,grant:&Value,ledger:&[Value],waiters:&[Value],now:u64)->bool{
    let reserved=grant["reservedMegabytes"].as_u64().unwrap_or(0);
    let request=json!({"id":grant["id"],"operation":grant["operation"],"priority":grant["priority"],"minimumJobs":grant["jobs"],"preferredJobs":grant["jobs"],
        "fixedMegabytes":reserved,"perJobMegabytes":0,"minimumMegabytes":reserved,"cpuPerJob":grant["cpu"].as_u64().unwrap_or(1).max(1)});
    let quote=json!({"request":request,"arrivedAtMs":now,"pid":grant["pid"],"startMs":grant["startMs"],"upgrade":true});
    let asked:Vec<Value>=waiters.iter().filter(|row|row["request"]["id"]!=grant["id"]).cloned().chain(std::iter::once(quote)).collect();
    evaluate(policy,host,ledger,&asked,now as Number,&||false)
        .and_then(|evaluation|evaluation["decisions"].as_array()?.iter().find(|row|row["id"]==grant["id"]).map(|row|row["verdict"]=="admit")).unwrap_or(false)
}

/// 🧯️ The decision a graph reservation may act on when it asks for more than it holds: an admission is never larger than the plain paid decision, a paid decision that waits wins, and anything that is not an admission, or has no paid counterpart, is kept. Mirrors `settleGraphPlanDecisionV1`.
/// @see ../🧪️tests/🧯️growth-overgrant/🦀️.rs
pub fn settle_graph_plan_decision<'a>(found:&'a Value,paid:Option<&'a Value>)->&'a Value{
    let Some(paid)=paid else{return found};
    if found["verdict"]!="admit"{return found}
    if paid["verdict"]!="admit"||paid["reservedMegabytes"].as_f64()<found["reservedMegabytes"].as_f64(){paid}else{found}
}

/// 🧮 Evaluates a separately paid graph owner without lending another reservation's spare balance.
pub fn evaluate_paid_graph(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,
    cancelled:&dyn Fn()->bool,
)->Option<Value>{
    let mut observation=queue::decide_with_plan_loans(policy,host,&charge::shed_unit_peaks(policy,charged(ledger),waiters,now),waiters,now,cancelled,false)?;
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
#[path = "../🧪️tests/🪢️in-place-growth/🦀️partial.rs"]
mod in_place_growth_partial;
#[cfg(test)]
#[path = "../🧪️tests/🪁️backfill-horizon/🦀️.rs"]
mod backfill_horizon;

#[cfg(test)]
#[path = "../🧪️tests/🪪️footprint/🦀️.rs"]
mod footprint_tests;

#[cfg(test)]
#[path = "../🧪️tests/💳️charge-report/🦀️.rs"]
mod charge_report_tests;

#[cfg(test)]
#[path = "🧪️tests/physical-charges.rs"]
mod physical_charges_tests;

#[cfg(test)]
#[path = "../🧪️tests/🪙️job-tokens/🦀️.rs"]
mod job_token_tests;
