//! 💳️ Reservation accounting for ramping, retained, idle and elastic grants.
use super::{age, fraction, observed, protocol, reserved, Field, Number};
use serde_json::Value;

fn fixed_scope(grant:&Value)->bool{grant.text("rebuildScopeMode")=="fixed-retained"}

pub(super) fn retains(grant:&Value)->bool{
    !grant.yes("quiet")&&(grant.yes("retainReservation")||grant.yes("footprintUnknown")||grant.has("mandatoryMegabytes")||grant.text("operation")=="graph-plan")
}

pub(super) fn ramping(memory:&Value,grant:&Value,now:Number)->bool{
    !grant.yes("quiet")&&age(grant,now)<grant.optional("rampMilliseconds").unwrap_or(memory.number("rampMilliseconds"))
}

pub(super) fn idle_at_gate(memory:&Value,grant:&Value,now:Number)->bool {
    memory.optional("rampIdleAfterMilliseconds").zip(memory.optional("rampIdleObservedBasisPoints")).zip(grant.optional("observedMegabytes"))
        .is_some_and(|((after,basis),used)|age(grant,now)>=after&&used*10_000.<reserved(grant)*basis)
}

/// 💤️ The measured charge of a grant that has outlived its operation's work.
pub(crate) fn idle(memory:&Value,grant:&Value,now:Number)->Option<Number>{
    let rules=memory.get("idle")?;
    let used=grant.optional("observedMegabytes")?;
    let low=now-grant.optional("lowSinceMs")?;
    if grant.has("mandatoryMegabytes")||fixed_scope(grant)||grant.text("operation")=="graph-plan"||grant.has("holder")||grant.text("label")=="graph-farm"||grant.yes("quiet")
        ||grant.has("lentSinceMs")||grant.text("phase")=="rebuild"||grant.has("rebuildBookedAtMs")
        ||used*10_000.>=reserved(grant)*rules.optional("releaseBasisPoints").unwrap_or_else(||rules.number("observedBasisPoints")){return None;}
    let childless=grant.optional("childlessSinceMs").map_or(-1.,|start|now-start);
    let cutoff=rules.number("childlessAfterMilliseconds");
    if low<rules.number("afterMilliseconds")&&(childless<cutoff||low<cutoff){return None;}
    if used<=0.&&grant.yes("retainReservation") {return Some(0.);}
    let keep=if matches!(grant.text("operation"),"interactive-service"|"unadmitted-run"){rules.optional("serviceKeepMegabytes").unwrap_or_else(||rules.number("keepMegabytes"))}else{rules.number("keepMegabytes")};
    Some(reserved(grant).min(keep.max(fraction(used,rules.number("keepBasisPoints")).ceil())))
}

/// 📉️ The least a settled or idle ramping grant is charged above what it holds: the constant `rampIdleKeepMegabytes`, or, for a class with a measured curve, only that curve's growth margin above what it holds.
fn keep_floor(memory:&Value,grant:&Value)->Number{
    let constant=memory.number("rampIdleKeepMegabytes");
    match (memory.get("elastic"),grant.optional("curveMegabytes")){
        (Some(rules),Some(curve))=>{
            let held=observed(grant);
            constant.min(held+rules.number("marginMinimumMegabytes").max(fraction((curve-held).max(0.),rules.number("curveKeepBasisPoints")).ceil()))
        }
        _=>constant,
    }
}

/// 🪨️ The least a grant that carries a measured `unitPeakMegabytes` is ever charged: its peak plus `memory.unitPeak.marginBasisPoints`, never more than it reserved; zero without the rule, without a peak, for a quiet grant. Every shrink (settled, elastic, idle, resident-only) stays above it, so a later spike never meets a budget a shrink gave away.
/// @see ../🟦️.ts (`unitPeakHostMegabytesV1`)
pub(super) fn unit_peak(memory:&Value,grant:&Value)->Number{
    let Some(rules)=memory.get("unitPeak") else{return 0.};
    if grant.yes("quiet"){return 0.;}
    grant.optional("unitPeakMegabytes").map_or(0.,|peak|reserved(grant).min((peak*(10_000.+rules.number("marginBasisPoints"))/10_000.).ceil()))
}

/// 🪨️ Releases the unit-peak floor of every idle grant that no waiting growth belongs to: it runs no unit and cannot start one without asking a growth request first, so its peak is not memory it can use; the idle charge applies as to a grant without a peak. A grant a growth waits for keeps its floor, the share of that growth. Returns the ledger itself when nothing is released.
/// @see ../🟦️.ts (`shedIdleUnitPeaksV1`)
pub(super) fn shed_unit_peaks(policy:&Value,ledger:Vec<Value>,waiters:&[Value],now:Number)->Vec<Value>{
    let memory=&policy["memory"];
    if memory.get("unitPeak").is_none()||memory.get("idle").is_none(){return ledger;}
    let growing:std::collections::HashSet<&str>=waiters.iter().filter_map(|waiter|{
        let parent=waiter["request"].text("label").strip_prefix("unit-growth:")?;
        ledger.iter().any(|grant|grant.text("id")==parent&&!grant.has("lentSinceMs")).then_some(parent)
    }).collect();
    let shed:Vec<bool>=ledger.iter().map(|grant|grant.has("unitPeakMegabytes")&&!growing.contains(grant.text("id"))&&idle(memory,grant,now).is_some()).collect();
    if !shed.contains(&true){return ledger;}
    ledger.into_iter().zip(shed).map(|(mut grant,shed)|{
        if shed{if let Some(row)=grant.as_object_mut(){row.remove("unitPeakMegabytes");}}
        grant
    }).collect()
}

fn kept_before_idle(memory:&Value,grant:&Value,now:Number)->Number{
    kept_by_age(memory,grant,now).min(elastic(memory,grant,now).unwrap_or(Number::INFINITY))
}

/// 📉️ The charge of a ramping grant by its age and what it holds; the plateau reclaim of its measured peak ([`elastic`]) is applied by [`kept_before_idle`].
fn kept_by_age(memory:&Value,grant:&Value,now:Number)->Number{
    if let Some(start)=memory.optional("childStartMegabytes").filter(|_|grant.has("holder")||grant.text("label")=="graph-farm"){
        return reserved(grant).min(observed(grant).max(grant.number("jobs")*start));
    }
    let keep=keep_floor(memory,grant);
    if let Some((after,basis))=memory.optional("settledAfterMilliseconds").zip(memory.optional("settledKeepBasisPoints")){
        if age(grant,now)>=after&&observed(grant)>0. {return reserved(grant).min(keep.max(fraction(observed(grant),basis).ceil()));}
    }
    if let Some(basis)=memory.optional("rampIdleKeepBasisPoints").filter(|_|memory.has("rampIdleKeepMegabytes")&&idle_at_gate(memory,grant,now)){
        return reserved(grant).min(keep.max(fraction(observed(grant),basis).ceil()));
    }
    reserved(grant)
}

pub(super) fn kept(memory:&Value,grant:&Value,now:Number)->Number{
    if grant.yes("footprintUnknown"){return reserved(grant);}
    kept_before_idle(memory,grant,now).min(idle(memory,grant,now).unwrap_or(Number::INFINITY)).min(unobserved(memory,grant,now).unwrap_or(Number::INFINITY)).max(unit_peak(memory,grant))
}

fn settled(memory:&Value,grant:&Value,now:Number)->Number{
    let rules=memory.optional("settledAfterMilliseconds").zip(memory.optional("retainedKeepMegabytes")).zip(memory.optional("retainedKeepBasisPoints"));
    if let Some(((after,minimum),basis))=rules {
        if grant.text("operation")!="graph-plan"&&!grant.has("holder")&&observed(grant)>0.&&age(grant,now)>=after{
            return reserved(grant).min(fraction(observed(grant),basis).ceil().max(observed(grant)+minimum));
        }
    }
    reserved(grant)
}

/// 🫥️ What the ledger charges a grant whose tree was never measured once it is older than `memory.unobserved.afterMilliseconds`: the larger of `keepMegabytes` and `keepBasisPoints` of its reservation, capped by it; `None` while young, measured, a graph plan, a farm child, quiet or fixed-scope.
/// @see ../🟦️.ts (`unobservedHostMegabytesV1`)
pub(super) fn unobserved(memory:&Value,grant:&Value,now:Number)->Option<Number>{
    let rules=memory.get("unobserved")?;
    if grant.yes("footprintUnknown")||grant.optional("observedMegabytes").is_some()||fixed_scope(grant)||grant.text("operation")=="graph-plan"||grant.has("holder")||grant.text("label")=="graph-farm"||grant.yes("quiet")
        ||age(grant,now)<rules.number("afterMilliseconds"){return None;}
    Some(reserved(grant).min(rules.number("keepMegabytes").max(fraction(reserved(grant),rules.number("keepBasisPoints")).ceil())))
}

fn elastic(memory:&Value,grant:&Value,now:Number)->Option<Number>{
    let rules=memory.get("elastic")?;
    let peak=grant.optional("peakMegabytes")?;
    if grant.yes("quiet")||grant.has("holder")||grant.text("label")=="graph-farm"||grant.number("observations")<rules.number("minimumObservations"){return None;}
    let elapsed=age(grant,now)-rules.number("warmupMilliseconds");
    if elapsed<0.{return None;}
    let held=observed(grant);
    let reserved=reserved(grant);
    let minimum=rules.number("marginMinimumMegabytes");
    let target=if grant.text("operation")=="graph-plan"{
        let kept=held.max(fraction(peak,rules.number("planPeakKeepBasisPoints")).ceil());
        kept+minimum.max(fraction((reserved-kept).max(0.),rules.number("classKeepBasisPoints")).ceil())
    }else{
        let rise=rules.number("riseFactor")*grant.number("riseMegabytes");
        let curve=fraction((grant.number("curveMegabytes")-held).max(0.),rules.number("curveKeepBasisPoints")).ceil();
        held+minimum.max(rise).max(curve)
    }.min(reserved);
    let convergence=rules.number("convergeMilliseconds");
    Some(reserved-((reserved-target)*elapsed.min(convergence)/convergence).floor())
}

pub(super) fn charged(memory:&Value,grant:&Value,now:Number)->Number{
    if fixed_scope(grant)||grant.yes("footprintUnknown"){return reserved(grant);}
    if grant.has("mandatoryMegabytes"){return grant.number("mandatoryMegabytes").max(observed(grant)).max(unit_peak(memory,grant));}
    settled(memory,grant,now).min(elastic(memory,grant,now).unwrap_or_else(||reserved(grant)))
        .min(idle(memory,grant,now).unwrap_or_else(||reserved(grant)))
        .min(unobserved(memory,grant,now).unwrap_or_else(||reserved(grant)))
        .min(super::ladder::serving_in(memory,grant,now).unwrap_or_else(||reserved(grant)))
        .max(unit_peak(memory,grant))
}

pub(super) struct Charge<'a>{pub memory:&'a Value,pub share:Number,pub now:Number}

impl Charge<'_>{
    pub(super) fn reservation(&self,grant:&Value)->Number{
        if grant.yes("footprintUnknown"){return reserved(grant);}
        let base=if retains(grant){charged(self.memory,grant,self.now)}
            else if ramping(self.memory,grant,self.now){kept(self.memory,grant,self.now)}else{unit_peak(self.memory,grant)};
        let peak=grant.optional("peakMegabytes").zip(grant.optional("observedMegabytes"));
        let past=self.memory.has("elastic")&&peak.is_some_and(|(peak,held)|held*10_000.<peak*self.memory["elastic"].number("planPeakKeepBasisPoints"));
        if grant.text("operation")=="graph-plan"&&!past&&grant.number("wantedMegabytes")>reserved(grant)
            &&self.memory.optional("settledAfterMilliseconds").is_none_or(|after|age(grant,self.now)<after){
            base.max(self.share.min(grant.number("wantedMegabytes")))
        }else{base}
    }

    pub fn unrealized(&self,grant:&Value,held:Number)->Number{
        if grant.yes("footprintUnknown"){return reserved(grant);}
        let full=self.reservation(grant);
        let raw=(full-held).max(0.);
        let raw=match self.memory.optional("rampLookaheadMilliseconds").filter(|_|ramping(self.memory,grant,self.now)&&!fixed_scope(grant)){
            Some(look)=>{
                let ramp=grant.optional("rampMilliseconds").unwrap_or(self.memory.number("rampMilliseconds"));
                raw.min(((full*(age(grant,self.now)+look).min(ramp)/ramp).ceil()-held).max(0.))
            }
            None=>raw,
        };
        let raw=raw.max((grant.number("mandatoryMegabytes")-held).max(0.));
        if grant.text("operation")=="graph-plan"&&retains(grant)
            &&age(grant,self.now)>=self.memory.number("rampMilliseconds")+protocol().number("graphPlanRetainBoundMilliseconds"){
            raw.min(fraction(observed(grant),protocol().number("graphPlanRetainUnrealizedBasisPoints")).floor())
        }else{raw}
    }

    pub fn committed(&self,grant:&Value)->Number{
        self.committed_with(grant,grant.optional("observedMegabytes"))
    }

    pub fn committed_with(&self,grant:&Value,held:Option<Number>)->Number{
        if grant.yes("footprintUnknown"){return reserved(grant);}
        if retains(grant)||ramping(self.memory,grant,self.now){self.reservation(grant).max(held.unwrap_or(0.))}
        else{held.unwrap_or_else(||unobserved(self.memory,grant,self.now).unwrap_or_else(||reserved(grant))).max(unit_peak(self.memory,grant))}
    }
}
