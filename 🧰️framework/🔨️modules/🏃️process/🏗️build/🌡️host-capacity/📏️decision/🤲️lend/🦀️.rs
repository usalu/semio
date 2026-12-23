//! 🤲️ Applies parent reservations and idle-batch borrowing around the shared queue decision.

use super::{age, charge::{kept, ramping, retains}, fraction, observed, protocol, queue, reserved, EvaluationContext, Field, Number};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

struct Loan<'a>{holder:&'a str,fixed:Number,per_job:Number}

fn interactive(waiter:&Value)->bool{
    let request=&waiter["request"];
    request.text("priority")=="interactive"&&!waiter.yes("upgrade")&&!waiter.yes("grow")&&!request.yes("elastic")&&!request.yes("quiet")&&!waiter.has("rebuild")
}

fn idle_reservations(policy:&Value,ledger:&[Value],waiters:&[Value],now:Number)->Option<Vec<Value>>{
    let memory=&policy["memory"];
    let basis=memory.optional("rampIdleObservedBasisPoints")?;
    if !policy["wait"].yes("interactiveAhead"){return None;}
    let mut wanted=waiters.iter().filter(|row|interactive(row)).map(|row|{
        let request=&row["request"];
        request.optional("minimumMegabytes").unwrap_or_else(||request.number("fixedMegabytes")+request.number("minimumJobs")*request.number("perJobMegabytes"))
    }).sum::<Number>();
    if wanted<=0.{return None;}
    let protocol=protocol();
    let mut lenders: Vec<_>=ledger.iter().filter_map(|grant|{
        let used=grant.optional("observedMegabytes")?;
        let default=if grant.text("operation")=="command"{"batch"}else{"interactive"};
        if grant.has("mandatoryMegabytes")||grant.has("lentSinceMs")||!grant.yes("retainReservation")||grant.yes("quiet")||grant.has("holder")||grant.text("operation")=="graph-plan"
            ||grant.named("priority").unwrap_or(default)!="batch"||age(grant,now)<protocol.number("idleLendAfterMilliseconds")||used*10_000.>=reserved(grant)*basis{return None;}
        let keep=reserved(grant).min(protocol.number("idleLendKeepMegabytes").max(fraction(used,protocol.number("idleLendKeepBasisPoints")).ceil()));
        let len=reserved(grant)-keep;
        (len>0.).then_some((grant.text("id"),len))
    }).collect();
    lenders.sort_by(|(a,left),(b,right)|right.total_cmp(left).then_with(||a.encode_utf16().cmp(b.encode_utf16())));
    let mut taken=HashMap::new();
    for (id,memory) in lenders{
        if wanted<=0.{break;}
        let lend=memory.min(wanted);
        taken.insert(id,lend);
        wanted-=lend;
    }
    (!taken.is_empty()).then(||adjust(ledger,&taken))
}

/// ⛓️ The parents whose growth waited `wait.deadlockMilliseconds` for memory, with the ids of those growth waiters.
/// @see ../🟦️.ts (`stalledHostGrowthsV1`)
pub(crate) fn stalled_growths<'a>(policy:&Value,ledger:&'a [Value],waiters:&'a [Value],now:Number)->Vec<(&'a str,&'a str)>{
    let Some(limit)=policy["wait"].optional("deadlockMilliseconds")else{return Vec::new();};
    waiters.iter().filter_map(|waiter|{
        let request=&waiter["request"];
        let parent=request.text("label").strip_prefix("unit-growth:")?;
        (ledger.iter().any(|grant|grant.text("id")==parent&&!grant.has("lentSinceMs"))&&now-waiter.number("arrivedAtMs")>=limit).then(||(parent,request.text("id")))
    }).collect()
}

/// ⛓️ A grant that holds under the idle release share of its reservation since `wait.deadlockMilliseconds` and is a plain run: what a build blocked on the lock of another run looks like to the ledger.
/// @see ../🟦️.ts (`blockedHostGrantV1`)
pub(crate) fn blocked(policy:&Value,grant:&Value,now:Number)->bool{
    let Some(idle)=policy["memory"].get("idle")else{return false;};
    let Some(limit)=policy["wait"].optional("deadlockMilliseconds")else{return false;};
    let Some((low,used))=grant.optional("lowSinceMs").zip(grant.optional("observedMegabytes"))else{return false;};
    now-low>=limit&&used*10_000.<reserved(grant)*idle.optional("releaseBasisPoints").unwrap_or_else(||idle.number("observedBasisPoints"))
        &&!grant.has("mandatoryMegabytes")&&!grant.has("lentSinceMs")&&!grant.yes("quiet")&&!grant.has("holder")&&grant.text("operation")!="graph-plan"&&grant.text("label")!="graph-farm"&&!grant.text("label").starts_with("unit-growth:")
}

/// ⛓️ Books every blocked grant outside the family of a stalled growth at what it holds: the break of a wait-for cycle. Of the stalled parents that are blocked themselves one keeps its booking, the one whose growth is prioritised, else the oldest.
/// @see ../🟦️.ts (`lendIdleToStalledGrowthV1`)
fn growth_loan(policy:&Value,ledger:&[Value],waiters:&[Value],stalled:&[(&str,&str)],now:Number)->Option<Vec<Value>>{
    if stalled.is_empty(){return None;}
    let mut parents:HashSet<_>=stalled.iter().map(|(parent,_)|*parent).collect();
    let keeper=stalled.iter().filter(|(parent,_)|ledger.iter().any(|grant|grant.text("id")==*parent&&blocked(policy,grant,now))).filter_map(|(parent,id)|{
        let waiter=waiters.iter().find(|row|row["request"].text("id")==*id)?;
        Some((waiter["request"].text("priority")!="top",waiter.number("arrivedAtMs"),*id,*parent))
    }).min_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.total_cmp(&b.1)).then_with(||a.2.cmp(b.2))).map(|row|row.3);
    if let Some(keeper)=keeper{parents.retain(|parent|*parent==keeper||!ledger.iter().any(|grant|grant.text("id")==*parent&&blocked(policy,grant,now)));}
    let taken:HashMap<_,_>=ledger.iter().filter(|grant|!parents.contains(grant.text("id"))&&blocked(policy,grant,now)&&observed(grant).ceil()<reserved(grant)).map(|grant|(grant.text("id"),reserved(grant)-observed(grant).ceil())).collect();
    (!taken.is_empty()).then(||adjust(ledger,&taken))
}

fn adjust(ledger:&[Value],taken:&HashMap<&str,Number>)->Vec<Value>{
    ledger.iter().cloned().map(|mut grant|{
        if let Some(taken)=taken.get(grant.text("id")){grant["reservedMegabytes"]=json!((reserved(&grant)-taken).max(0.));}
        grant
    }).collect()
}

fn parent_view(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    let now=context.now;
    let memory=&policy["memory"];
    let keep=protocol().number("lendKeepBasisPoints");
    let holders:HashMap<_,_>=ledger.iter().filter(|grant|!grant.has("lentSinceMs")&&!grant.has("holder")&&!grant.yes("quiet")&&!retains(grant)&&ramping(memory,grant,now)).map(|grant|(grant.text("id"),grant)).collect();
    let mut charges:HashMap<&str,(Number,Number)>=HashMap::new();
    for child in ledger.iter().filter(|grant|!grant.has("lentSinceMs")){
        if let Some(holder)=child.named("holder").filter(|id|holders.contains_key(id)){
            let (held,seen)=charges.entry(holder).or_default();
            *held+=reserved(child);
            *seen+=observed(child);
        }
    }
    let mut named:Vec<_>=waiters.iter().enumerate().filter(|(_,waiter)|waiter["request"].named("holder").is_some_and(|id|holders.contains_key(id))
        &&waiter["request"].yes("elastic")&&!waiter.yes("upgrade")&&!waiter.yes("grow")).collect();
    if charges.is_empty()&&named.is_empty(){return queue::decide_in(policy,host,ledger,waiters,context,true);}
    let mut room=HashMap::new();
    for id in charges.keys().copied().chain(named.iter().map(|(_,waiter)|waiter["request"].text("holder"))){
        let holder=holders[id];
        let (held,seen)=charges.get(id).copied().unwrap_or_default();
        let own=(observed(holder)-seen).max(0.);
        let retained=own.max(fraction(reserved(holder),keep).floor());
        let unrealized=(kept(memory,holder,now)-observed(holder)).max(0.);
        room.insert(id,(reserved(holder)-retained-held).min(unrealized-held).max(0.));
    }
    let charged:HashMap<_,_>=charges.into_iter().map(|(id,(held,_))|(id,held)).collect();
    let ledger=adjust(ledger,&charged);
    named.sort_by(|(_,a),(_,b)|a.number("arrivedAtMs").total_cmp(&b.number("arrivedAtMs"))
        .then_with(||a["request"].text("id").encode_utf16().cmp(b["request"].text("id").encode_utf16())));
    let mut loans=HashMap::new();
    let mut priced=HashMap::new();
    for (index,waiter) in named{
        if (context.cancelled)(){return None;}
        let request=&waiter["request"];
        let holder=request.text("holder");
        let room=room.get_mut(holder)?;
        let fixed=request.number("fixedMegabytes");
        let per_job=request.number("perJobMegabytes");
        let jobs=(request.number("minimumJobs")as i64..=request.number("preferredJobs")as i64).rev().find(|&jobs|fixed+jobs as Number*per_job<=*room).unwrap_or(0);
        if jobs==0{continue;}
        *room-=fixed+jobs as Number*per_job;
        loans.insert(request.text("id"),Loan{holder,fixed,per_job});
        let mut row=waiter.clone();
        row["request"]["preferredJobs"]=json!(jobs);
        row["request"]["fixedMegabytes"]=json!(0);
        row["request"]["perJobMegabytes"]=json!(0);
        priced.insert(index,row);
    }
    if priced.is_empty(){return queue::decide_in(policy,host,&ledger,waiters,context,true);}
    let mut free=host.clone();
    free["availableMegabytes"]=host["totalMegabytes"].clone();
    let unpriced:Vec<_>=ledger.iter().cloned().map(|mut grant|{
        grant["reservedMegabytes"]=json!(0);grant["observedMegabytes"]=json!(0);grant
    }).collect();
    let (mut lent,mut remaining)=(Vec::new(),Vec::new());
    for (index,waiter) in waiters.iter().enumerate(){
        if let Some(row)=priced.remove(&index){lent.push(row);}else{remaining.push(waiter.clone());}
    }
    let mut evaluated=queue::decide_in(policy,&free,&unpriced,&lent,context,true)?;
    let decisions=evaluated["decisions"].as_array_mut()?;
    let original:HashMap<_,_>=waiters.iter().map(|row|(row["request"].text("id"),row)).collect();
    let mut taken=HashMap::new();
    let mut started=Vec::new();
    for row in decisions.iter_mut().filter(|row|row.text("verdict")=="admit"){
        let id=row.text("id").to_owned();
        let loan=loans.get(id.as_str())?;
        let source=original.get(id.as_str())?;
        let request=&source["request"];
        let jobs=row.number("jobs");
        let charge=loan.fixed+jobs*loan.per_job;
        *taken.entry(loan.holder).or_default()+=charge;
        row["reservedMegabytes"]=json!(charge);
        row["reason"]=json!("lent");
        let mut grant=json!({"id":id,"operation":request["operation"],"jobs":jobs,"cpu":jobs*request.number("cpuPerJob"),
            "reservedMegabytes":charge,"admittedAtMs":now,"observedMegabytes":null,"pid":source["pid"],"bootAtMs":0,"holder":loan.holder,"accountingBasis":"parent-loan"});
        for name in ["startMs","session"]{if let Some(value)=source.get(name){grant[name]=value.clone();}}
        if let Some(key)=request.get("exclusiveKey"){grant["exclusiveKey"]=key.clone();}
        started.push(grant);
    }
    let mut ledger=adjust(&ledger,&taken);
    ledger.extend(started);
    let mut rest=queue::decide_in(policy,host,&ledger,&remaining,context,true)?;
    decisions.append(rest["decisions"].as_array_mut()?);
    rest["decisions"]=json!(decisions);
    Some(rest)
}


pub(super) fn evaluate(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    let now=context.now;
    let plain=parent_view(policy,host,ledger,waiters,context)?;
    let stalled=stalled_growths(policy,ledger,waiters,now);
    let lent=idle_reservations(policy,ledger,waiters,now);
    let Some(loaned)=growth_loan(policy,lent.as_deref().unwrap_or(ledger),waiters,&stalled,now).or(lent)else{return Some(plain);};
    let asking:HashSet<_>=waiters.iter().filter(|waiter|interactive(waiter)).map(|row|row["request"].text("id")).chain(stalled.iter().map(|(_,id)|*id)).collect();
    let plain_rows=plain["decisions"].as_array()?;
    if !plain_rows.iter().any(|row|asking.contains(row.text("id"))&&row.text("verdict")=="wait"){return Some(plain);}
    let mut after=parent_view(policy,host,&loaned,waiters,context)?;
    let next:HashMap<_,_>=after["decisions"].as_array()?.iter().map(|row|(row.text("id"),row)).collect();
    let mut decisions=Vec::with_capacity(plain_rows.len());
    for row in plain_rows{
        let id=row.text("id");
        let changed=next.get(id).copied().unwrap_or(row);
        if asking.contains(id){decisions.push(changed.clone());}
        else if row.text("verdict")=="admit"{
            if changed.text("verdict")=="admit"{decisions.push(changed.clone());}
            else{decisions.push(json!({"id":id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":"queue-order"}));}
        }else{decisions.push(row.clone());}
    }
    after["decisions"]=json!(decisions);
    Some(after)
}
