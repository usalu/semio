//! 🛤️ The light lane of host admission: small requests start at once against memory the heavy requests cannot consume.

use super::{floor,fraction,Field,Number,Value};
use serde_json::json;

/// 🛤️ The least memory a request needs to start: its minimum, never more than its fixed memory plus its least jobs.
fn need(request:&Value)->Number{
    let least=request["fixedMegabytes"].as_f64().unwrap_or_default()+request.number("minimumJobs")*request.number("perJobMegabytes");
    request.optional("minimumMegabytes").map_or(least,|minimum|minimum.min(least))
}

/// 🛤️ Whether a waiter is a small request of the light lane (no growth, upgrade, rebuild, elastic, quiet, prerequisite, lent, exclusive or inherited request, least need within `maximum`).
fn is_small(maximum:Number,ledger:&[Value],waiter:&Value)->bool{
    let request=&waiter["request"];
    !waiter.yes("upgrade")&&!waiter.yes("grow")&&!waiter.has("rebuild")&&!request.yes("elastic")&&!request.yes("quiet")&&!request.yes("prerequisite")
        &&request.text("priority")!="lent"&&!request.has("exclusiveKey")&&!request.has("inherit")
        &&!request.text("label").strip_prefix("unit-growth:").is_some_and(|id|ledger.iter().any(|grant|grant.text("id")==id&&!grant.has("lentSinceMs")))&&need(request)<=maximum
}

pub(super) fn parked(policy:&Value,ledger:&[Value],waiter:&Value,now:Number)->bool{
 let Some(lane)=policy.get("lightLane")else{return false};let borrowers:Vec<&Value>=ledger.iter().filter(|grant|grant.text("operation")!="interactive-service"&&grant["admission"].text("reason")=="lane-loan").collect();
 !borrowers.is_empty()&&is_small(lane.number("maximumRequestMegabytes"),ledger,waiter)&&!borrowers.iter().any(|grant|grant["pid"]==waiter["pid"])&&policy["wait"].optional("agingMilliseconds").is_none_or(|aging|now-waiter["request"].optional("queuedSinceMs").unwrap_or(waiter.number("arrivedAtMs"))<aging)
}

/// 🛤️ Whether a running grant uses the light lane: a small grant of this machine's own work (neither lent out, quiet nor of the class `lent`).
/// @see ../🟦️.ts (`hostLaneGrantV1`)
fn lane_grant(maximum:Number,grant:&Value)->bool{!grant.has("lentSinceMs")&&!grant.yes("quiet")&&grant.text("priority")!="lent"&&grant.number("reservedMegabytes")<=maximum}

fn queue_order_wait(id:&Value)->Value{json!({"id":id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":"queue-order"})}

/// 🛤️ Admits the small requests of the queue at once against the declared lane (`lightLane` of the policy) and answers their decisions, the host without the lane and the rest of the queue for the heavy decision. Small requests (see `is_small`) are admitted (reason `light-lane`) in arrival order while small grants, this round's admissions and its need stay within `megabytes` and the pressure is not critical. Heavy requests see the host without the unused lane. `None` only when the policy declares no lane. Mirrors `hostLightLaneV1`.
pub(super) fn light_lane(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value])->Option<(Vec<Value>,Value,Vec<Value>)>{
    let lane=policy.get("lightLane")?;
    let (megabytes,maximum)=(lane.number("megabytes"),lane.number("maximumRequestMegabytes"));
    let megabytes=lane.optional("scaleBasisPoints").map_or(megabytes,|basis|megabytes.min(fraction(host.number("totalMegabytes"),basis).floor()));
    let small=|waiter:&Value|->bool{is_small(maximum,ledger,waiter)};
    let held:Number=ledger.iter().filter(|grant|lane_grant(maximum,grant)).map(|grant|grant.number("reservedMegabytes")).sum();
    let memory=&policy["memory"];
    let total=host.number("totalMegabytes");
    let reserve=memory.optional("interactiveReserveBasisPoints").map_or(0.,|basis|total.min(fraction(total,basis).floor().min(memory.optional("interactiveReserveMaximumMegabytes").unwrap_or(total)).max(memory.number("interactiveReserveMinimumMegabytes"))));
    let ceiling=fraction((total-floor(policy,total)-reserve).max(0.),memory.number("budgetBasisPoints")).floor();
    let others:Number=ledger.iter().filter(|grant|!grant.has("lentSinceMs")&&!lane_grant(maximum,grant)).map(|grant|grant.number("reservedMegabytes")).sum();
    let megabytes=megabytes.min((ceiling-others).max(0.));
    let borrowers:Vec<&Value>=ledger.iter().filter(|grant|grant.text("operation")!="interactive-service"&&grant["admission"].text("reason")=="lane-loan").collect();
    let held=if borrowers.is_empty(){held}else{0.};
    let mut candidates:Vec<&Value>=waiters.iter().filter(|waiter|small(waiter)).collect();
    candidates.sort_by(|left,right|left.number("arrivedAtMs").total_cmp(&right.number("arrivedAtMs")).then_with(||left["request"].text("id").cmp(right["request"].text("id"))));
    let is_borrower=|grant:&Value|grant.text("operation")!="interactive-service"&&grant["admission"].text("reason")=="lane-loan";
    let covered=|pid:&Value|->Number{borrowers.iter().filter(|grant|&grant["pid"]==pid).map(|grant|(grant.number("reservedMegabytes")-grant.number("observedMegabytes")).max(0.)).sum::<Number>()-ledger.iter().filter(|grant|&grant["pid"]==pid&&!is_borrower(grant)&&lane_grant(maximum,grant)).map(|grant|grant.number("reservedMegabytes")).sum::<Number>()};
    let mut taken=0.;
    let mut paid:Vec<(Value,Number)>=Vec::new();
    let mut decisions=Vec::new();
    for waiter in candidates{
        let request=&waiter["request"];
        let reserved=need(request);
        let own=borrowers.iter().any(|grant|grant["pid"]==waiter["pid"]);
        let spent=paid.iter().find(|(pid,_)|pid==&waiter["pid"]).map_or(0.,|(_,sum)|*sum);
        if host.text("pressure")!="critical"&&(borrowers.is_empty()||own&&spent+reserved<=covered(&waiter["pid"]))&&held+taken+reserved<=megabytes{
            taken+=reserved;
            if own{match paid.iter_mut().find(|(pid,_)|pid==&waiter["pid"]){Some(entry)=>entry.1+=reserved,None=>paid.push((waiter["pid"].clone(),reserved))}}
            decisions.push(json!({"id":request["id"],"verdict":"admit","jobs":request["minimumJobs"],"reservedMegabytes":reserved,"reason":"light-lane"}));
        }
    }
    let admitted:std::collections::HashSet<&str>=decisions.iter().map(|row|row.text("id")).collect();
    let rest:Vec<Value>=waiters.iter().filter(|waiter|!admitted.contains(waiter["request"].text("id"))).cloned().collect();
    let mut heavy=host.clone();
    heavy["availableMegabytes"]=json!((host.number("availableMegabytes")-if borrowers.is_empty(){(megabytes-held).max(0.)}else{0.}).max(0.));
    Some((decisions,heavy,rest))
}

/// 🎟️ The loan of an idle light lane: while no small request waits and no small grant runs in the lane, the nonresident head of the line whose least need fits only with the lane borrows it (reason `lane-loan`), once it waited `wait.headOfLineMilliseconds` or at once when nothing of ours runs, so a feasible heavy request never starves behind unused memory. One borrower at a time: its grant carries the reason `lane-loan`, so `light_lane` books the whole lane as taken and a small request waits (reason `queue-order`) until it ends. Other requests keep their decision without the lane.
/// @see ../🟦️.ts (`lendHostLaneV1`)
pub(super) fn lend_lane(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,context:super::EvaluationContext<'_>)->Option<Value>{
    let maximum=policy.get("lightLane")?.number("maximumRequestMegabytes");
    let small_ids:std::collections::HashSet<&str>=waiters.iter().filter(|waiter|is_small(maximum,ledger,waiter)).map(|waiter|waiter["request"].text("id")).collect();
    let rows=evaluation["decisions"].as_array()?;
    if ledger.iter().any(|grant|grant.text("operation")!="interactive-service"&&grant["admission"].text("reason")=="lane-loan"){return Some(evaluation);}
    let growing:std::collections::HashSet<&str>=waiters.iter().filter_map(|waiter|waiter["request"].text("label").strip_prefix("unit-growth:")).filter(|parent|ledger.iter().any(|grant|grant.text("id")==*parent&&!grant.has("lentSinceMs"))).collect();
    let others:Vec<&Value>=ledger.iter().filter(|grant|!growing.contains(grant.text("id"))).collect();
    if !small_ids.is_empty()||lane_host.number("availableMegabytes")>=host.number("availableMegabytes")||others.iter().any(|grant|lane_grant(maximum,grant)){return Some(evaluation);}
    let queued=|id:&str|waiters.iter().find(|waiter|waiter["request"].text("id")==id);
    let Some(head)=rows.iter().find(|row|row.text("verdict")=="wait"&&row.text("reason")=="memory"&&queued(row.text("id")).is_some_and(|waiter|waiter["request"].text("priority")!="lent"))else{return Some(evaluation);};
    let head_id=head.text("id");
    let waiter=queued(head_id)?;
    if waiter["request"].text("operation")=="interactive-service"{return Some(evaluation);}
    let alone=!others.iter().any(|grant|!grant.has("lentSinceMs"));
    let now=context.now;
    let patient=policy["wait"].optional("headOfLineMilliseconds").is_some_and(|limit|now-waiter["request"].optional("queuedSinceMs").unwrap_or(waiter.number("arrivedAtMs"))>=limit);
    if !alone&&!patient{return Some(evaluation);}
    let mut full=super::lend::evaluate(policy,host,ledger,waiters,context)?;
    if !full["decisions"].as_array()?.iter().any(|row|row.text("id")==head_id&&row.text("verdict")=="admit"){return Some(evaluation);}
    let before:std::collections::HashMap<&str,&Value>=rows.iter().map(|row|(row.text("id"),row)).collect();
    let decisions:Vec<Value>=full["decisions"].as_array()?.iter().map(|row|{
        if row.text("id")==head_id{
            let mut borrowed=row.clone();
            borrowed["reason"]=json!("lane-loan");
            borrowed["trace"]=json!({"spareMegabytes":row["trace"].optional("spareMegabytes").unwrap_or(0.),"ahead":row["trace"].optional("ahead").unwrap_or(0.),"rule":row["trace"].get("rule").cloned().unwrap_or_else(||json!("room"))});
            borrowed
        }else if let Some(prior)=before.get(row.text("id")).filter(|prior|prior.text("verdict")=="admit"){(*prior).clone()}
        else if row.text("verdict")=="admit"{queue_order_wait(&row["id"])}
        else{row.clone()}
    }).collect();
    full["decisions"]=json!(decisions);
    Some(full)
}

/// 🤲 The idle light lane given to the lent class: a request of another machine (`lent`) is decided, and the spare memory is reported, against the host with the lane given back whenever the lane is idle (no small request waits, no small grant runs in it, no borrower holds it), so a 16 GB worker lends the free memory it really has. It parks nobody: the grant carries no `lane-loan` marker, so a later small request is admitted by the lane at once. Only the lent requests change their decision; the local requests keep theirs.
/// @see ../🟦️.ts (`lendHostLaneToLentV1`)
pub(super) fn lend_lane_to_lent(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,context:super::EvaluationContext<'_>)->Option<Value>{
    let maximum=policy.get("lightLane")?.number("maximumRequestMegabytes");
    let lent:std::collections::HashSet<&str>=waiters.iter().filter(|waiter|waiter["request"].text("priority")=="lent"&&!waiter.yes("upgrade")&&!waiter.yes("grow")).map(|waiter|waiter["request"].text("id")).collect();
    let rows=evaluation["decisions"].as_array()?;
    if lent.is_empty()||lane_host.number("availableMegabytes")>=host.number("availableMegabytes")||rows.iter().any(|row|row.text("reason")=="lane-loan")||ledger.iter().any(|grant|grant.text("operation")!="interactive-service"&&grant["admission"].text("reason")=="lane-loan"){return Some(evaluation);}
    if waiters.iter().any(|waiter|is_small(maximum,ledger,waiter))||ledger.iter().any(|grant|lane_grant(maximum,grant)&&policy["wait"].optional("agingMilliseconds").is_none_or(|aging|context.now-grant.number("admittedAtMs")<aging)){return Some(evaluation);}
    let mut full=super::lend::evaluate(policy,host,ledger,waiters,context)?;
    let before:std::collections::HashMap<&str,&Value>=rows.iter().map(|row|(row.text("id"),row)).collect();
    let decisions:Vec<Value>=full["decisions"].as_array()?.iter().map(|row|if lent.contains(row.text("id")){row.clone()}else{before.get(row.text("id")).map_or_else(||row.clone(),|prior|(*prior).clone())}).collect();
    full["decisions"]=json!(decisions);
    Some(full)
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
