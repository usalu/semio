//! 📸️ Projects the scheduler's fair queue and shares from a consistent read.

use super::{number, policy, rank, service_cost, store_protocol, text, SCHEMA};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn row(job: &Value, position: Option<usize>, now: u64) -> Option<Value> {
    let tickets = job["tickets"].as_object()?;
    let mut agents: Vec<_> = tickets.values().map(|ticket| text(&ticket["agent"])).collect::<BTreeSet<_>>().into_iter().collect();
    agents.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let started = job["startedAt"].as_u64();
    let waited = started.unwrap_or(now).saturating_sub(job["submittedAt"].as_u64()?);
    let mut row = json!({"jobId":job["id"],"key":job["key"],"class":job["class"],"priority":job["priority"],"depth":job["depth"],"owner":job["owner"],
        "agents":agents,"tickets":tickets.len(),"reserveMegabytes":job["reserveMegabytes"],"waitedMs":waited});
    if job["top"] == true { row["top"] = json!(true); }
    if let Some(position) = position { row["position"] = json!(position); }
    if let Some(started) = started { row["runMs"] = json!(now.saturating_sub(started)); }
    if job["progress"].is_object() { row["progress"] = job["progress"].clone(); }
    if job["stopping"] == true { row["stopping"] = json!(true); }
    Some(row)
}

pub fn effective(policy: &Value, job: &Value, now: u64) -> i64 {
    if job["top"] == true { return rank("top"); }
    let age = i128::from(now) - i128::from(number(&job["submittedAt"]));
    let periods = age.div_euclid(i128::from(number(&policy["agingMs"])));
    i128::from(rank("interactive")).min(i128::from(rank(text(&job["priority"]))) + periods) as i64
}

pub fn pick(policy: &Value, waiting: &[(&Value, i64)], tag: impl Fn(&Value) -> u64) -> Option<usize> {
    let band = waiting.iter().map(|row| row.1).max()?;
    let least = waiting.iter().filter(|row| row.1 == band).map(|row| tag(row.0)).min()?;
    let slack = number(&policy["fairnessSlack"]) * 1000;
    waiting.iter().enumerate().filter(|(_, row)| row.1 == band && tag(row.0) <= least.saturating_add(slack))
        .min_by_key(|(_, row)| (std::cmp::Reverse(number(&row.0["depth"])), tag(row.0), number(&row.0["seq"])))
        .map(|(index, _)| index)
}

fn queue<'a>(jobs: impl Iterator<Item = &'a Value>, state: &Value, now: u64) -> Option<Vec<Value>> {
    let mut waiting: Vec<_> = jobs.map(|job| (job, effective(policy(), job, now))).collect();
    let mut global = state["virtualTime"].as_u64()?;
    let mut tags: BTreeMap<_, _> = state["agents"].as_object()?.iter().map(|(name, agent)| (name.as_str(), number(&agent["vt"]))).collect();
    let mut result = Vec::with_capacity(waiting.len());
    while !waiting.is_empty() {
        let tag = |job: &Value| tags.get(text(&job["owner"])).copied().unwrap_or_default().max(global);
        let index = pick(policy(), &waiting, tag)?;
        let (job, _) = waiting.swap_remove(index);
        global = tag(job);
        let cost = service_cost(job["reserveMegabytes"].as_u64()?, job["weight"].as_u64()?)?;
        tags.insert(text(&job["owner"]), global.checked_add(cost)?);
        result.push(row(job, Some(result.len() + 1), now)?);
    }
    Some(result)
}

pub(super) fn ticket_position(state:&Value,id:&str,at:u64)->Option<usize>{
    queue(state["jobs"].as_object()?.values().filter(|row|row["status"]=="queued"),state,at)?
        .iter().position(|row|row["id"]==id).map(|index|index+1)
}

pub fn project(state: &Value, now: u64, budget: u64) -> Option<Value> {
    let jobs = state["jobs"].as_object()?;
    let mut running: Vec<_> = jobs.values().filter(|job| job["status"] == "running").collect();
    running.sort_by_key(|job| number(&job["seq"]));
    if running.len() as u64 > number(&policy()["maxConcurrent"])
        || jobs.len().saturating_sub(running.len()) as u64 > number(&policy()["maxQueued"])
        || !jobs.values().all(|job| matches!(job["status"].as_str(), Some("running" | "queued"))) { return None; }
    let reserved: u64 = running.iter().map(|job| number(&job["reserveMegabytes"])).try_fold(0u64, u64::checked_add)?;
    let running: Vec<_> = running.into_iter().map(|job| row(job, None, now)).collect::<Option<_>>()?;
    let queued = queue(jobs.values().filter(|job| job["status"] == "queued"), state, now)?;
    let known = state["agents"].as_object()?;
    let total = known.values().map(|agent| number(&agent["served"])).try_fold(0u64, u64::checked_add)?;
    let mut counts: BTreeMap<&str, (usize, usize)> = known.keys().map(|name| (name.as_str(), (0, 0))).collect();
    for job in &running { counts.entry(job["owner"].as_str()?).or_default().0 += 1; }
    for job in &queued { counts.entry(job["owner"].as_str()?).or_default().1 += 1; }
    let shares: serde_json::Map<_, _> = counts.into_iter().map(|(name, (running, queued))| {
        let served = number(&state["agents"][name]["served"]);
        let share = if total == 0 { 0.0 } else { (served as f64 * 1000.0 / total as f64).round() / 1000.0 };
        (name.to_owned(), json!({"running":running,"queued":queued,"served":served,"share":share}))
    }).collect();
    let finished = state["finished"].as_array()?;
    let finished = &finished[finished.len().saturating_sub(number(&store_protocol()["finishedRows"]) as usize)..];
    Some(json!({"version":1,"atMs":now,"hostBudgetMegabytes":budget,"reservedMegabytes":reserved,"running":running,"queued":queued,"perAgentShare":shares,"finished":finished}))
}

pub fn say(language: &str, key: &str, values: &[(&str, String)]) -> String {
    let mut remaining = text(&SCHEMA["definitions"]["Messages"]["const"][key][language]);
    let mut output = String::new();
    while let Some((before, after)) = remaining.split_once('{') {
        let Some((field, next)) = after.split_once('}') else { break; };
        output.push_str(before);
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == field) { output.push_str(value); }
        else { output.push_str(&format!("{{{field}}}")); }
        remaining = next;
    }
    output.push_str(remaining);
    output
}

pub fn format(snapshot: &Value, language: &str) -> Option<Vec<String>> {
    let running = snapshot["running"].as_array()?;
    let queued = snapshot["queued"].as_array()?;
    if running.is_empty() && queued.is_empty() { return Some(vec![say(language, "idle", &[])]); }
    let mut lines = vec![say(language, "header", &[("running", running.len().to_string()), ("queued", queued.len().to_string()),
        ("reserved", snapshot["reservedMegabytes"].to_string()), ("budget", snapshot["hostBudgetMegabytes"].to_string())])];
    let top = |job: &Value| if job["top"] == true { say(language, "topMark", &[]) } else { String::new() };
    let fields = |job: &Value| Some([
        ("top", top(job)), ("key", text(&job["key"]).into()), ("class", text(&job["class"]).into()),
        ("reserve", job["reserveMegabytes"].to_string()), ("agents", job["agents"].as_array()?.iter().map(text).collect::<Vec<_>>().join(",")),
    ]);
    for job in running {
        let mut values = Vec::from(fields(job)?);
        let progress = &job["progress"];
        let progress = if progress.is_object() {
            say(language, "progress", &[("phase", text(&progress["phase"]).into()), ("done", progress["done"].to_string()), ("total", progress["total"].to_string())])
        } else { String::new() };
        let stopping = if job["stopping"] == true { say(language, "stopping", &[]) } else { String::new() };
        values.extend([("seconds", (number(&job["runMs"]) / 1000).to_string()), ("progress", progress), ("stopping", stopping)]);
        lines.push(say(language, "runningRow", &values));
    }
    for job in queued {
        let mut values = Vec::from(fields(job)?);
        values.extend([("position", job["position"].to_string()), ("priority", text(&job["priority"]).into()),
            ("depth", job["depth"].to_string()), ("seconds", (number(&job["waitedMs"]) / 1000).to_string())]);
        lines.push(say(language, "queuedRow", &values));
    }
    let shares = &snapshot["perAgentShare"];
    let mut names = super::store::ordered_keys(shares)?;
    names.sort_by(|left, right| {
        let index = |name: &str| name.parse::<u32>().ok().filter(|index| *index != u32::MAX && index.to_string() == name);
        (index(left).is_none(), index(left)).cmp(&(index(right).is_none(), index(right)))
            .then_with(|| left.encode_utf16().cmp(right.encode_utf16()))
    });
    for name in names {
        let share = &shares[&name];
        let percent = (share["share"].as_f64()? * 100.0).round() as u64;
        lines.push(say(language, "share", &[("agent", name), ("running", share["running"].to_string()), ("queued", share["queued"].to_string()),
            ("served", share["served"].to_string()), ("percent", percent.to_string())]));
    }
    Some(lines)
}
