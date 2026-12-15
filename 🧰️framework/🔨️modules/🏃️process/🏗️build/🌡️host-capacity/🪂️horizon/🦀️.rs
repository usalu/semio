//! 🪂️ The backfill horizon: whether a request that fits the spare memory may run ahead of a head of the line that does not fit yet, because it ends before the head could start anyway. The port of `hostBackfillV1` of the TypeScript twin, checked against the same fixtures.
//! @see ./🟦️.ts
//! @see ./🧬️schema/🔣️.json
use super::{Field,Number};
use serde_json::Value;

/// 🏃️ One running grant: what it is charged, how long it runs and its learned duration.
#[derive(Clone,Copy)]
pub(super) struct Running{pub megabytes:Number,pub age:Number,pub duration:Option<Number>}

/// 📋️ Everything the delay test reads.
pub(super) struct Facts<'a>{
    pub need:Number,pub spare:Number,pub drained:Number,pub backfilled:Number,pub candidate:Number,
    pub duration:Option<Number>,pub prior:Option<Number>,pub cold_ahead:Number,pub running:&'a [Running],
}

/// ⏳️ How long a running grant is expected to run on: the rest of its learned duration, and a share of it more once it outlived it; a grant without one is expected to run `max(assumedDurationMilliseconds, age x unlearnedElapsedBasisPoints)` in all, `None` when the policy assumes no duration.
fn remaining(policy:&Value,grant:Running)->Option<Number>{
    let Some(duration)=grant.duration else{
        let assumed=policy.optional("assumedDurationMilliseconds")?;
        return Some(assumed.max((grant.age*policy.optional("unlearnedElapsedBasisPoints").unwrap_or(10_000.)/10_000.).floor())-grant.age);
    };
    Some(if grant.age<duration{duration-grant.age}else{(duration*policy.number("overdueBasisPoints")/10_000.).floor()})
}

/// 🕰️ The time until the running grants of known duration have freed what the head lacks, `None` when they never do.
fn head_start(policy:&Value,facts:&Facts<'_>)->Option<Number>{
    let mut lacking=facts.need-facts.spare;
    if lacking<=0.{return Some(0.);}
    let mut ending:Vec<_>=facts.running.iter().copied().filter_map(|grant|remaining(policy,grant).map(|time|(time,grant.megabytes))).collect();
    ending.sort_by(|left,right|left.0.total_cmp(&right.0));
    for (time,megabytes) in ending{lacking-=megabytes;if lacking<=0.{return Some(time);}}
    None
}

/// 🥶️ How long a request that runs for `duration`, stretched by the margin, outlasts the start of the head.
fn cold_charge(policy:&Value,duration:Number,start:Number)->Number{
    ((duration*(10_000.+policy.number("horizonMarginBasisPoints"))/10_000.).ceil()-start).max(0.)
}

/// 🪂️ Whether the request may run ahead: the head lacks memory, the memory admitted ahead stays within its share of what the host could give out, and the request, with the margin, ends before the head starts; a request without a learned duration takes its prior or the assumed duration and may outlast the start as long as the charges of the cold requests ahead of the head stay within `coldDelayMilliseconds`.
pub(super) fn admits(policy:&Value,facts:&Facts<'_>)->bool{
    if facts.need-facts.spare<=0.{return false;}
    if facts.backfilled+facts.candidate>(facts.drained*policy.number("maximumBasisPoints")/10_000.).floor(){return false;}
    let Some(duration)=facts.duration.or(facts.prior).or_else(||policy.optional("assumedDurationMilliseconds"))else{return false;};
    let Some(start)=head_start(policy,facts)else{return false;};
    if facts.duration.is_some(){return duration*(10_000.+policy.number("horizonMarginBasisPoints"))<=start*10_000.;}
    let charge=cold_charge(policy,duration,start);
    charge==0.||policy.optional("coldDelayMilliseconds").is_some_and(|limit|(facts.cold_ahead+1.)*charge<=limit)
}
