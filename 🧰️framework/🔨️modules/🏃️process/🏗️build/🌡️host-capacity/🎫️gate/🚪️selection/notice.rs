//! ⏳️ Renders the progress lines of a waiting request exactly as the authored host capacity catalogue words them.
//! @see ../../🧪️tests/🪧️wait-notice/🟦️.ts
use super::{GatePolicy, Pending};
use semio_framework_capacity_decision::{self as decision, Blocker};
use semio_framework_capacity_ledger::{Roster, Value};
use semio_framework_capacity_sampling as sampling;
use std::time::{Duration, Instant};

/// 🔢️ Prints a number the way the catalogue's other clients print theirs: integral values without a fraction.
pub fn number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0. && value.abs() < 1e21 { format!("{:.0}", value + 0.) } else { value.to_string() }
}

fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let name = tail.find('}').map(|close| &tail[..close]).filter(|name| !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_lowercase()));
        match name {
            Some(name) => {
                match values.iter().find(|(key, _)| *key == name) {
                    Some((_, value)) => out.push_str(value),
                    None => { out.push('{'); out.push_str(name); out.push('}'); }
                }
                rest = &tail[name.len() + 1..];
            }
            None => { out.push('{'); rest = tail; }
        }
    }
    out.push_str(rest);
    out
}

fn messages(language: &str) -> &'static Value { &sampling::SCHEMA["definitions"]["Messages"]["const"][language] }
fn text(language: &str, key: &str) -> String { messages(language)[key].as_str().unwrap_or_default().to_owned() }

/// 🧾️ The measured facts behind one waiting tick of an ordinary capacity request.
#[derive(Clone, Debug)]
pub struct Facts {
    operation: String,
    seconds: u64,
    need: f64,
    spare: f64,
    available: f64,
    floor: f64,
    held: f64,
    taken: f64,
    lane: f64,
    charge: f64,
    budget: Option<f64>,
    shortfall: Option<f64>,
    unreachable: Option<f64>,
    load: Option<f64>,
    running: usize,
    ahead: usize,
    blockers: Vec<Blocker>,
    limit_seconds: Option<u64>,
}

/// 💡️ A capacity wait: its reason and, for an ordinary request, the facts of the tick; equality is the reason alone.
#[derive(Clone, Debug)]
pub struct Capacity { pub reason: String, pub facts: Option<Box<Facts>> }

impl Capacity { pub fn new(reason: &str) -> Self { Self { reason: reason.into(), facts: None } } }
impl PartialEq for Capacity { fn eq(&self, other: &Self) -> bool { self.reason == other.reason } }
impl Eq for Capacity {}

pub(super) fn facts(policy: &GatePolicy, pending: &Pending<'_>, host: &Value, roster: &Roster, full: &Value, now: u64) -> Option<Box<Facts>> {
    measure(policy.plan.document(), &pending.waiter["request"], pending.arrived_at, host, roster, full, now)
}

/// 📏️ Measures one waiting tick of `request` against the evaluation `full` of the locked roster.
pub fn measure(policy: &Value, request: &Value, arrived_at: u64, host: &Value, roster: &Roster, full: &Value, now: u64) -> Option<Box<Facts>> {
    let id = request["id"].as_str()?;
    let decisions = full["decisions"].as_array()?;
    let position = decisions.iter().position(|row| row["id"] == id)?;
    let mine = &decisions[position];
    let number = |value: &Value, key: &str| value[key].as_f64().unwrap_or_default();
    let (floor, total) = (number(full, "floorMegabytes"), number(host, "totalMegabytes"));
    let taken: f64 = decisions[..position].iter().map(|row| number(row, "reservedMegabytes")).sum();
    let spare = number(full, "headroomMegabytes") - taken;
    let booked = (number(request, "fixedMegabytes") + number(request, "minimumJobs") * number(request, "perJobMegabytes")).min((total - floor).max(0.));
    let minimum = request["minimumMegabytes"].as_f64().unwrap_or(booked).min(booked);
    let least = request["floorMegabytes"].as_f64().unwrap_or(minimum).min(minimum);
    let arrival = request["queuedSinceMs"].as_u64().unwrap_or(arrived_at);
    let age = now.saturating_sub(arrival);
    let after = policy["wait"]["headOfLineMilliseconds"].as_u64().unwrap_or(60000).max(request["expectedMilliseconds"].as_u64().unwrap_or(0));
    let need = if least < minimum && (number(full, "reachableMegabytes") < minimum || age >= after) { least } else { minimum };
    let available = number(host, "availableMegabytes");
    let held = number(full, "unrealizedMegabytes");
    let memory = mine["reason"] == "memory";
    let reachable = number(full, "reachableMegabytes");
    let wait = &policy["wait"];
    let limit = wait[if request["priority"] == "batch" { "deadlineBatchMilliseconds" } else { "deadlineInteractiveMilliseconds" }].as_u64();
    let waited = now.saturating_sub(arrived_at);
    Some(Box::new(Facts {
        operation: request["operation"].as_str()?.to_owned(), seconds: (waited as f64 / 1000.).round() as u64,
        need, spare, available, floor, held, taken, lane: number(full, "laneMegabytes"), charge: number(full, "chargedMegabytes"),
        budget: (full["binding"] == "budget").then(|| available - number(full, "laneMegabytes") - number(full, "chargedMegabytes") - floor - held - number(full, "headroomMegabytes")),
        shortfall: (memory && need > spare).then(|| need - spare),
        unreachable: (memory && least > reachable).then(|| reachable.floor().max(0.)),
        load: host["load"].as_f64(), running: roster.grants.len(), ahead: position,
        blockers: decision::blockers(policy, &roster.grants, &roster.waiters, full, id, now as f64, 3),
        limit_seconds: limit.filter(|limit| waited >= *limit).map(|limit| (limit as f64 / 1000.).round() as u64),
    }))
}

impl Facts {
    fn behind(&self, language: &str) -> String {
        if self.blockers.is_empty() { return text(language, "blockerHost"); }
        let states = &messages(language)["blockerStates"];
        let template = text(language, "blocker");
        self.blockers.iter().map(|row| fill(&template, &[("label", row.label.clone()), ("state", states[row.state].as_str().unwrap_or_default().to_owned()),
            ("jobs", row.jobs.to_string()), ("megabytes", number(row.megabytes))])).collect::<Vec<_>>().join(", ")
    }

    /// 🔑️ The identity of what the request stands behind: state and label of each blocker and whether it is past its wait limit.
    pub fn key(&self) -> (String, bool) {
        (self.blockers.iter().map(|row| format!("{}:{}", row.state, row.label)).collect::<Vec<_>>().join("|"), self.limit_seconds.is_some())
    }

    fn reason_text(language: &str, reason: &str) -> String { messages(language)["reasons"][reason].as_str().unwrap_or(reason).to_owned() }

    /// 📣️ The whole progress line of the tick.
    pub fn line(&self, language: &str, reason: &str) -> String {
        let term = |name: &str, megabytes: f64| if megabytes == 0. { String::new() } else { fill(&text(language, name), &[("megabytes", number(megabytes))]) };
        let (lane, charge) = (term("waitingLane", self.lane), term("waitingCharge", self.charge));
        let budget = self.budget.map_or_else(String::new, |megabytes| fill(&text(language, "waitingBudget"), &[("megabytes", number(megabytes))]));
        let short = self.shortfall.map_or_else(String::new, |megabytes| fill(&text(language, "waitingShort"), &[("megabytes", number(megabytes))]))
            + &self.unreachable.map_or_else(String::new, |reachable| fill(&text(language, "waitingUnreachable"), &[("reachable", number(reachable))]));
        let mut line = fill(&text(language, "waiting"), &[("seconds", self.seconds.to_string()), ("operation", self.operation.clone()),
            ("reason", Self::reason_text(language, reason)), ("need", number(self.need)), ("spare", number(self.spare)), ("available", number(self.available)),
            ("held", number(self.held)), ("taken", number(self.taken)), ("lane", lane), ("charge", charge), ("budget", budget), ("short", short), ("floor", number(self.floor)),
            ("load", self.load.map_or_else(|| "n/a".into(), number)), ("running", self.running.to_string()), ("ahead", self.ahead.to_string()), ("behind", self.behind(language))]);
        if let Some(limit) = self.limit_seconds {
            line += &fill(&text(language, "pastDeadline"), &[("limit", limit.to_string()), ("holders", self.behind(language))]);
        }
        line
    }

    /// 🔁️ The short line that only keeps a long wait alive for a supervisor reading the log.
    pub fn again(&self, language: &str, reason: &str) -> String {
        fill(&text(language, "waitingAgain"), &[("seconds", self.seconds.to_string()), ("operation", self.operation.clone()), ("reason", Self::reason_text(language, reason))])
    }
}

/// 🪧️ What one waiting tick writes.
#[derive(Debug, Eq, PartialEq)]
pub enum Notice { Full, Again, None }

/// 🪧️ Decides at each tick whether to write the full line, the short keep-alive line or nothing.
#[derive(Default)]
pub struct Cadence { previous: Option<(String, String, bool, Instant)> }

impl Cadence {
    pub fn tick(&mut self, reason: &str, blockers: &str, past: bool, now: Instant) -> Notice {
        let heartbeat = Duration::from_millis(sampling::SCHEMA["definitions"]["Protocol"]["const"]["waitNoticeMilliseconds"].as_u64().expect("wait notice interval"));
        let notice = match &self.previous {
            Some((r, b, p, at)) if r == reason && b == blockers && *p == past => if now.saturating_duration_since(*at) >= heartbeat { Notice::Again } else { Notice::None },
            _ => Notice::Full,
        };
        if notice != Notice::None { self.previous = Some((reason.into(), blockers.into(), past, now)); }
        notice
    }
}

/// 📣️ The notice that a holder released its own orphaned empty grant (`grantReleased`), in the language of the environment (`SEMIO_LANGUAGE`, else `LANG`, else English since the contract has no other source).
/// @see ../../🧪️tests/♻️reclaim/🟦️.ts
pub fn released_message(language: &str, row: &Value, now: u64) -> String {
    let idle = now.saturating_sub(row["lowSinceMs"].as_u64().unwrap_or(now)) / 1000;
    text(language, "grantReleased")
        .replace("{operation}", row["operation"].as_str().unwrap_or_default()).replace("{id}", row["id"].as_str().unwrap_or_default())
        .replace("{reserved}", &row["reservedMegabytes"].as_u64().unwrap_or(0).to_string())
        .replace("{observed}", &row["observedMegabytes"].as_u64().unwrap_or(0).to_string()).replace("{idle}", &idle.to_string())
}

/// 🗣️ Writes `released_message` to `out` in the environment's language.
pub fn write_released(out: &mut dyn std::io::Write, row: &Value, now: u64) -> std::io::Result<()> {
    let setting = std::env::var("SEMIO_LANGUAGE").or_else(|_| std::env::var("LANG")).unwrap_or_default();
    writeln!(out, "{}", released_message(if setting.to_lowercase().starts_with("de") { "de" } else { "en" }, row, now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_holders_of_a_refusal_equal_the_shared_vectors_and_the_named_refusal_has_both_languages() {
        let vectors: Value = serde_json::from_str(include_str!("../../🧪️tests/🫙️holders/🧬️vectors.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            assert_eq!(holders(Some(&serde_json::json!({"others": case["others"]}))), case["holders"].as_str().unwrap(), "{case}");
        }
        assert_eq!(holders(None), "");
        let facts = Unreachable { least: 2048., possible: 1333., floor: 3276., total: 16384., foreign: 11775. };
        let named = unreachable_refusal("repo run", &facts, 180_000, "Claude 2963 MB");
        assert!(named.contains("mainly Claude 2963 MB") && named.contains("vor allem von Claude 2963 MB"), "{named}");
        assert!(!unreachable_refusal("repo run", &facts, 180_000, "").contains("mainly"));
    }

    #[test]
    fn waiting_lines_equal_the_retired_ts_client_in_both_languages() {
        let neutral: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let stored: Value = serde_json::from_str(include_str!("../../🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json")).unwrap();
        let corpus: Value = serde_json::from_str(include_str!("../../🧪️tests/🧾️blockers/🧫️fixtures/wait-lines.json")).unwrap();
        let worlds: Vec<&Value> = ["decisions", "agents"].iter().flat_map(|key| stored[*key].as_array().unwrap()).collect();
        for row in corpus["rows"].as_array().unwrap() {
            let world = worlds.iter().find(|world| world["name"] == row["world"]).unwrap();
            let mut policy = neutral["policy"].clone();
            if let Some(quiet) = world["policy"].get("maximumQuiet") { policy["memory"]["maximumQuiet"] = quiet.clone(); }
            let roster = Roster { grants: world["ledger"].as_array().unwrap().clone(), waiters: world["queue"].as_array().unwrap().clone() };
            let now = world["nowMs"].as_u64().unwrap();
            let evaluation = decision::evaluate(&policy, &world["host"], &roster.grants, &roster.waiters, now as f64, &|| false).unwrap();
            let waiter = roster.waiters.iter().find(|waiter| waiter["request"]["id"] == row["id"]).unwrap();
            let facts = measure(&policy, &waiter["request"], waiter["arrivedAtMs"].as_u64().unwrap(), &world["host"], &roster, &evaluation, now).unwrap();
            let reason = row["reason"].as_str().unwrap();
            for language in ["en", "de"] {
                assert_eq!(facts.line(language, reason), row["lines"][language]["waiting"].as_str().unwrap(), "{} {} {language}", row["world"], row["id"]);
                assert_eq!(facts.again(language, reason), row["lines"][language]["again"].as_str().unwrap(), "{} {} {language}", row["world"], row["id"]);
            }
        }
    }

    #[test]
    fn the_wait_line_of_the_logged_gate_adds_up_with_the_charge_for_compressed_and_swapped_memory() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🪨️unit-peak/🧫️fixtures.json")).unwrap();
        let mut shipped = serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone();
        shipped.as_object_mut().unwrap().remove("lightLane");
        let mut uncapped = shipped.clone();
        uncapped["memory"]["pressureCharge"].as_object_mut().unwrap().remove("maximumBasisPoints");
        let log = &fixture["gateLog"];
        let mut host = fixture["host"].clone();
        for (key, value) in log["hostOverride"].as_object().unwrap() { host[key] = value.clone(); }
        let waiters: Vec<Value> = ["older", "newer"].iter().map(|key| {
            let mut waiter = fixture["waiter"].clone();
            waiter["request"]["id"] = log[*key]["id"].clone();
            waiter["request"]["perJobMegabytes"] = log[*key]["perJobMegabytes"].clone();
            waiter["arrivedAtMs"] = log[*key]["arrivedAtMs"].clone();
            waiter
        }).collect();
        let roster = Roster { grants: vec![fixture["busy"].clone()], waiters };
        let now = fixture["host"]["atMs"].as_u64().unwrap();
        for (rules, at, lines) in [(&uncapped, 1, &log["uncapped"]["lines"]), (&shipped, 0, &log["capped"]["line"])] {
            let evaluation = decision::evaluate(rules, &host, &roster.grants, &roster.waiters, now as f64, &|| false).unwrap();
            let facts = measure(rules, &roster.waiters[at]["request"], roster.waiters[at]["arrivedAtMs"].as_u64().unwrap(), &host, &roster, &evaluation, now).unwrap();
            for language in ["en", "de"] {
                let Some(expected) = lines[language].as_str() else { continue };
                let line = facts.line(language, "memory");
                assert!(line.starts_with(expected), "{language}: {line}");
            }
        }
    }

    #[test]
    fn reduced_wait_needs_and_eventual_floor_match_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/⏳️minimum-wait/minimum-wait.json")).unwrap();
        let neutral: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let request = serde_json::json!({"id":"minwait000000001","operation":"graph-plan","priority":"interactive","minimumJobs":1,"fixedMegabytes":fixture["wanted"],"perJobMegabytes":0,"minimumMegabytes":fixture["minimum"],"floorMegabytes":fixture["floor"]});
        let host = serde_json::json!({"totalMegabytes":16384,"availableMegabytes":5000,"load":0});
        let roster = Roster { grants: vec![], waiters: vec![] };
        for (index, reachable) in fixture["reachable"].as_array().unwrap().iter().enumerate() {
            let full = serde_json::json!({"floorMegabytes":2048,"unrealizedMegabytes":0,"headroomMegabytes":fixture["spare"],"laneMegabytes":fixture["lane"],"chargedMegabytes":fixture["charge"],"reachableMegabytes":reachable,"binding":"available","decisions":[{"id":"minwait000000001","reason":"memory"}]});
            let facts = measure(&neutral["policy"], &request, 0, &host, &roster, &full, fixture["ages"][index].as_u64().unwrap()).unwrap();
            for language in ["en", "de"] {
                let line = facts.line(language, "memory");
                assert!(line.contains(&format!("{} MB", fixture["need"][index].as_u64().unwrap())) && line.contains("100 MB") && line.contains("200 MB"));
                assert!(!line.contains("{lane}") && !line.contains("{charge}"));
                assert_eq!(facts.unreachable.is_some(), fixture["unreachable"][index].as_bool().unwrap());
            }
        }
    }

    #[test]
    fn the_release_notice_names_the_grant_in_both_languages_like_the_typescript_holder() {
        let row = serde_json::json!({"id":"reclaimxxxxxx","operation":"run","reservedMegabytes":3000,"observedMegabytes":0,"lowSinceMs":1000});
        assert_eq!(released_message("en", &row, 701_000), "[capacity] released the run grant reclaimxxxxxx: 3000 MB were reserved but only 0 MB held and no job or compiler ran under it for 700 s; the work that still runs here is no longer booked, so start it again to book capacity");
        assert!(released_message("de", &row, 701_000).starts_with("[capacity] die Zusage run reclaimxxxxxx wurde freigegeben: 3000 MB waren reserviert, aber nur 0 MB belegt und seit 700 s lief kein Job"));
    }

    #[test]
    fn cadence_writes_the_full_line_on_change_and_the_short_line_after_the_heartbeat() {
        let mut cadence = Cadence::default();
        let start = Instant::now();
        assert_eq!(cadence.tick("memory", "running:a", false, start), Notice::Full);
        assert_eq!(cadence.tick("memory", "running:a", false, start + Duration::from_secs(5)), Notice::None);
        assert_eq!(cadence.tick("memory", "running:b", false, start + Duration::from_secs(6)), Notice::Full);
        assert_eq!(cadence.tick("memory", "running:b", true, start + Duration::from_secs(7)), Notice::Full);
        assert_eq!(cadence.tick("memory", "running:b", true, start + Duration::from_secs(68)), Notice::Again);
        assert_eq!(cadence.tick("load", "running:b", true, start + Duration::from_secs(69)), Notice::Full);
    }
}

/// 🚫️ What a request that waits for memory no release can ever give is told: the least it needs against everything this host could give out even if every run of ours ended.
#[derive(Clone, Debug)]
pub struct Unreachable { least: f64, possible: f64, floor: f64, total: f64, foreign: f64 }

impl Unreachable {
    /// 📏️ The least memory the request needs, in megabytes.
    pub fn least_megabytes(&self) -> u64 { self.least as u64 }
    /// 📏️ The most memory this host could ever grant it, in megabytes.
    pub fn grantable_megabytes(&self) -> u64 { self.possible as u64 }
}

/// 🧮️ The facts of an unreachable request, `None` while its least need fits what the host could give out (the evaluation's `reachableMegabytes`).
pub fn unreachable(full: &Value, host: &Value, least: u64) -> Option<Unreachable> {
    let number = |value: &Value, key: &str| value[key].as_f64().unwrap_or_default();
    let (possible, floor, total) = (number(full, "reachableMegabytes").floor().max(0.), number(full, "floorMegabytes"), number(host, "totalMegabytes"));
    (least as f64 > possible).then(|| Unreachable { least: least as f64, possible, floor, total, foreign: (total - floor - possible).max(0.) })
}

/// 🫙️ The largest memory holders the host warden does not own, named for a refusal: at most `RefusalHolders.maximum` of its `others` by megabytes (ties by command), each as the command cut to `commandCharacters` and its megabytes, joined by `, `; empty when none is known.
/// @see ../../🧪️tests/🫙️holders/🐍️.py the independent reading of the same rule
pub fn holders(warden: Option<&Value>) -> String {
    let limit = &sampling::SCHEMA["definitions"]["RefusalHolders"]["const"];
    let (maximum, characters) = (limit["maximum"].as_u64().unwrap_or_default() as usize, limit["commandCharacters"].as_u64().unwrap_or_default() as usize);
    let mut rows: Vec<(String, f64)> = warden.and_then(|state| state["others"].as_array()).map(|rows| rows.iter().filter_map(|row| Some((row["command"].as_str()?.to_owned(), row["megabytes"].as_f64()?))).collect()).unwrap_or_default();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(&b.0)));
    rows.iter().take(maximum).map(|(command, megabytes)| format!("{} {} MB", command.chars().take(characters).collect::<String>(), number(megabytes.round()))).collect::<Vec<_>>().join(", ")
}

/// 🧶️ The refusal of a request whose hard floor exceeds everything this host could ever give out, in both catalogue languages, English first: the only refusal of a request for its size, since every other request is reshaped to the host.
/// @see ../../../🧶️reshape/🟦️.ts
pub fn never_refusal(operation: &str, full: &Value, host: &Value, least: u64, capacity: u64) -> String {
    let number_of = |value: &Value, key: &str| value[key].as_f64().unwrap_or_default();
    let (floor, total) = (number_of(full, "floorMegabytes"), number_of(host, "totalMegabytes"));
    ["en", "de"].map(|language| fill(messages(language)["errors"]["memoryNeverFits"].as_str().unwrap_or_default(), &[("operation", operation.to_owned()), ("minimum", number(least as f64)),
        ("total", number(total)), ("floor", number(floor)), ("capacity", number(capacity as f64)), ("needed", number(least as f64 + floor))])).join(" / ")
}

/// 🛑️ The final refusal of an unreachable request in both catalogue languages, English first; with named `holders` the message that names them, else the plain one.
pub fn unreachable_refusal(operation: &str, facts: &Unreachable, waited_milliseconds: u64, holders: &str) -> String {
    let key = if holders.is_empty() { "memoryUnreachable" } else { "memoryUnreachableNamed" };
    ["en", "de"].map(|language| fill(messages(language)["errors"][key].as_str().unwrap_or_default(), &[("operation", operation.to_owned()), ("minimum", number(facts.least)), ("possible", number(facts.possible)),
        ("floor", number(facts.floor)), ("total", number(facts.total)), ("foreign", number(facts.foreign)), ("needed", number(facts.least + facts.floor)), ("seconds", (waited_milliseconds / 1000).to_string()), ("holders", holders.to_owned())])).join(" / ")
}
