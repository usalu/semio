//! 🛤️ The light lane of host admission: small requests start at once against memory the heavy requests cannot consume.

use super::{floor,fraction,Field,Number,Value};
use serde_json::json;

/// 🛤️ Admits the small requests of the queue at once against the declared lane (`lightLane` of the policy) and answers their decisions, the host without the lane and the rest of the queue for the heavy decision. A request is small when it is no growth, upgrade, rebuild, elastic, quiet, prerequisite, lent or exclusive request and its least need is at most `maximumRequestMegabytes`. It is admitted (reason `light-lane`) in arrival order while the small grants of the ledger plus this round's lane admissions plus its need stay within `megabytes` and the pressure is not critical. The heavy requests see the host without the unused part of the lane. `None` only when the policy declares no lane. Mirrors `hostLightLaneV1`.
pub(super) fn light_lane(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value])->Option<(Vec<Value>,Value,Vec<Value>)>{
    let lane=policy.get("lightLane")?;
    let (megabytes,maximum)=(lane.number("megabytes"),lane.number("maximumRequestMegabytes"));
    let need=|request:&Value|->Number{
        let least=request["fixedMegabytes"].as_f64().unwrap_or_default()+request.number("minimumJobs")*request.number("perJobMegabytes");
        request.optional("minimumMegabytes").map_or(least,|minimum|minimum.min(least))
    };
    let small=|waiter:&Value|->bool{
        let request=&waiter["request"];
        !waiter.yes("upgrade")&&!waiter.yes("grow")&&!waiter.has("rebuild")&&!request.yes("elastic")&&!request.yes("quiet")&&!request.yes("prerequisite")
            &&request.text("priority")!="lent"&&!request.has("exclusiveKey")&&!request.has("inherit")
            &&!request.text("label").strip_prefix("unit-growth:").is_some_and(|id|ledger.iter().any(|grant|grant.text("id")==id&&!grant.has("lentSinceMs")))&&need(request)<=maximum
    };
    let held:Number=ledger.iter().filter(|grant|!grant.has("lentSinceMs")&&!grant.yes("quiet")&&grant.number("reservedMegabytes")<=maximum).map(|grant|grant.number("reservedMegabytes")).sum();
    let memory=&policy["memory"];
    let total=host.number("totalMegabytes");
    let reserve=memory.optional("interactiveReserveBasisPoints").map_or(0.,|basis|total.min(fraction(total,basis).floor().min(memory.optional("interactiveReserveMaximumMegabytes").unwrap_or(total)).max(memory.number("interactiveReserveMinimumMegabytes"))));
    let ceiling=fraction((total-floor(policy,total)-reserve).max(0.),memory.number("budgetBasisPoints")).floor();
    let others:Number=ledger.iter().filter(|grant|!grant.has("lentSinceMs")&&!(!grant.yes("quiet")&&grant.number("reservedMegabytes")<=maximum)).map(|grant|grant.number("reservedMegabytes")).sum();
    let megabytes=megabytes.min((ceiling-others).max(0.));
    let mut candidates:Vec<&Value>=waiters.iter().filter(|waiter|small(waiter)).collect();
    candidates.sort_by(|left,right|left.number("arrivedAtMs").total_cmp(&right.number("arrivedAtMs")).then_with(||left["request"].text("id").cmp(right["request"].text("id"))));
    let mut taken=0.;
    let mut decisions=Vec::new();
    for waiter in candidates{
        let request=&waiter["request"];
        let reserved=need(request);
        if host.text("pressure")!="critical"&&held+taken+reserved<=megabytes{
            taken+=reserved;
            decisions.push(json!({"id":request["id"],"verdict":"admit","jobs":request["minimumJobs"],"reservedMegabytes":reserved,"reason":"light-lane"}));
        }
    }
    let admitted:std::collections::HashSet<&str>=decisions.iter().map(|row|row.text("id")).collect();
    let rest:Vec<Value>=waiters.iter().filter(|waiter|!admitted.contains(waiter["request"].text("id"))).cloned().collect();
    let mut heavy=host.clone();
    heavy["availableMegabytes"]=json!((host.number("availableMegabytes")-(megabytes-held).max(0.)).max(0.));
    Some((decisions,heavy,rest))
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
