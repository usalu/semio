//! 🧗️ The class ladder of host admission: classes, class preemption, the charge of a serving service and the heavy rule, ported from the TypeScript twin and checked against the same vectors and the independent Python oracle.
use super::{protocol, Field, Number};
use serde_json::{json, Value};

const CLASSES: [&str; 4] = ["critical", "interactive", "batch", "speculative"];

/// 🧗️ The class a stored priority belongs to (`Protocol.ladder`: `top` is critical); `None` for `lent` and any unknown name.
/// @see ../🧪️tests/🧗️ladder/🦀️.rs
pub fn ladder_class(priority: &str) -> Option<&'static str> {
    CLASSES.iter().copied().find(|name| protocol()["ladder"][*name] == priority)
}

/// 🎯️ How hold-and-wait ranks a grant as a victim: speculative first (-1), batch and unnamed next (0), every other class last (1).
pub fn victim_rank(priority: Option<&str>, operation: &str) -> Number {
    match priority.unwrap_or(if operation == "command" { "batch" } else { "interactive" }) {
        "speculative" => -1.,
        "batch" => 0.,
        _ => 1.,
    }
}

/// ⏸️ Which grants a waiting request of a higher class takes back: only `critical` or `interactive` after `afterMilliseconds`, only speculative grants, youngest first, at most `victimLimit`; memory is relieved by `cancel` only, cores by `pause` for a pausable grant, else `cancel`; a plan that cannot admit the request is never started.
pub fn plan_class_preemption(rule: Option<&Value>, facts: &Value) -> Value {
    let none = |reason: &str| json!({"kind": "none", "reason": reason});
    let Some(rule) = rule else { return none("disabled") };
    let class = facts.text("class");
    if class != "critical" && class != "interactive" { return none("class"); }
    if facts.number("waitedMilliseconds") < rule.number("afterMilliseconds") { return none("young"); }
    let mut memory = (facts.number("needMegabytes") - facts.number("spareMegabytes")).max(0.);
    let mut cores = facts.number("missingCores").max(0.);
    if memory == 0. && cores == 0. { return none("fits"); }
    let mut pool: Vec<&Value> = facts["grants"].as_array().into_iter().flatten().filter(|grant| grant.text("class") == "speculative").collect();
    pool.sort_by(|left, right| right.number("admittedAtMs").total_cmp(&left.number("admittedAtMs")).then(left.text("id").cmp(right.text("id"))));
    let limit = rule.number("victimLimit") as usize;
    let mut victims: Vec<Value> = Vec::new();
    for grant in pool {
        if memory == 0. && cores == 0. { break; }
        if victims.len() >= limit { break; }
        if memory == 0. && (grant.yes("paused") || grant.number("cpu") == 0.) { continue; }
        let cancel = memory > 0. || !grant.yes("pausable");
        let megabytes = if cancel { grant.number("chargedMegabytes") } else { 0. };
        let freed = if grant.yes("paused") { 0. } else { grant.number("cpu") };
        victims.push(json!({"id": grant["id"], "action": if cancel { "cancel" } else { "pause" }, "releasedMegabytes": megabytes, "releasedCores": freed}));
        memory = (memory - megabytes).max(0.);
        cores = (cores - freed).max(0.);
    }
    if memory > 0. || cores > 0. { return none("short"); }
    let sum = |field: &str| victims.iter().map(|row| row.number(field)).sum::<Number>();
    json!({"kind": "preempt", "releasedMegabytes": sum("releasedMegabytes"), "releasedCores": sum("releasedCores"), "victims": victims})
}

/// ▶️ Whether a grant paused for a higher class continues: at once when the request was served, after `pauseMaximumMilliseconds` at the latest.
pub fn resume_class_pause(rule: &Value, facts: &Value) -> Value {
    if facts.yes("served") { return json!({"resume": true, "reason": "served"}); }
    if facts.number("pausedMilliseconds") >= rule.number("pauseMaximumMilliseconds") { return json!({"resume": true, "reason": "limit"}); }
    json!({"resume": false, "reason": "holding"})
}

/// 🍽️ What the ledger charges a resident service once its build is over: the larger of `keepMegabytes` and `keepBasisPoints` of what it measurably holds, never more than it reserved; `None` while it builds, is unmeasured, not yet due, rebooks its memory or the policy has no rule.
pub fn serving_megabytes(policy: &Value, grant: &Value, now: Number) -> Option<Number> { serving_in(&policy["memory"], grant, now) }

/// 🍽️ The serving charge by the `memory` part of the policy alone (what the ledger charge reads).
pub(super) fn serving_in(memory: &Value, grant: &Value, now: Number) -> Option<Number> {
    let rules = memory.get("serving")?;
    let since = grant.optional("servingSinceMs")?;
    let observed = grant.optional("observedMegabytes")?;
    if grant.text("operation") != "interactive-service" || grant.has("rebuildBookedAtMs") || now - since < rules.number("afterMilliseconds") { return None; }
    Some(grant.number("reservedMegabytes").min(rules.number("keepMegabytes").max((observed * rules.number("keepBasisPoints") / 10_000.).ceil())))
}

/// 🏋️ Whether a waiter is heavy: its whole need exceeds `wait.heavyBasisPoints` of the bookable memory and fits within `reachable` (what the host could give once everything of ours ended: a whole that never fits is not waited for); growth, lent, quiet, elastic, graph-plan, upgrade and rebuild requests never are.
pub fn heavy_waiter(policy: &Value, cap: Number, waiter: &Value, reachable: Number) -> bool {
    let Some(share) = policy["wait"].optional("heavyBasisPoints") else { return false };
    let request = &waiter["request"];
    if request.text("priority") == "lent" || request.yes("quiet") || request.yes("elastic") || request.text("operation") == "graph-plan" || waiter.yes("grow") || waiter.yes("upgrade") || waiter.has("rebuild") || request.text("label").starts_with("unit-growth:") { return false; }
    let whole = (request.number("fixedMegabytes") + request.number("preferredJobs") * request.number("perJobMegabytes")).min(cap);
    whole <= reachable && whole * 10_000. > (cap * policy["memory"].number("budgetBasisPoints") / 10_000.).floor() * share
}
