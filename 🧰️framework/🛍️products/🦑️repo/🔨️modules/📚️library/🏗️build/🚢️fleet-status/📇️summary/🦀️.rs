//! 📇️ The default view of `repo fleet status`: the detail report folded to what an agent acts on, derived from it alone, so the summary is
//! always derivable from the detail.
//!
//! @see ../🧬️schema/🔣️.json `Summary` and the `summary` policy

use crate::access::{compare, n, Q};
use crate::obj;
use crate::text::{disk_level, limit, policy};
use semio_framework_io_ordered_json::Json;
use std::cmp::Ordering;

/// ✂️ Cuts a text to `maximum` characters, the last one being an ellipsis.
pub fn cut(text: &str, maximum: usize) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() > maximum { characters[..maximum - 1].iter().collect::<String>() + "…" } else { text.to_owned() }
}

/// 🏷️ The name a command is known by: the first word without its directory, nothing for a hash.
pub fn command_name(command: Option<&str>) -> String {
    let word = command.and_then(|text| text.split(|character: char| character.is_whitespace()).next()).and_then(|text| text.rsplit('/').next()).unwrap_or("");
    let hash = word.len() >= 16 && word.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if hash || word.is_empty() { "-".into() } else { crate::aggregate::runs::slice_units(word, limit(&["runs", "whatCharacters"]) as usize) }
}

/// 👤️ Who runs it.
pub fn run_who(run: &Json) -> String {
    let who = if run.has("agent") { run.at("agent").text().to_owned() } else if run.has("session") {
        let session = run.at("session").text();
        session[session.find('.').map_or(0, |at| at + 1)..].to_owned()
    } else { "-".into() };
    crate::aggregate::runs::slice_units(&who, limit(&["runs", "whoCharacters"]) as usize)
}

/// 🔧️ What it runs.
pub fn run_what(run: &Json) -> String {
    if run.has("operation") { return run.at("operation").text().to_owned(); }
    let name = command_name(run.get("command").map(Q::text));
    if name != "-" { return name; }
    run.at("exclusive").list().first().map(|first| first.text().split(':').next().unwrap_or("")).map(|head| crate::aggregate::runs::slice_units(head, limit(&["runs", "whatCharacters"]) as usize)).unwrap_or_else(|| "-".into())
}

fn rate_rank(left: &(&String, &Json), right: &(&String, &Json)) -> Ordering {
    let first = |row: &Json| row.list().first().map_or(0.0, Q::num);
    let last = |row: &Json| row.list().last().map_or(0.0, Q::num);
    first(right.1).total_cmp(&first(left.1)).then(last(right.1).total_cmp(&last(left.1))).then(compare(left.0, right.0))
}

fn needs(row: &Json) -> bool {
    row.at("liveness").text() != "ready" || !row.at("refusal").is_null() || !row.at("fault").is_null()
        || (row.has("tree") && row.at("tree").at("verdict").text() != "ok")
        || (!row.at("memory").is_null() && !row.at("memory").at("absent").flag() && row.at("memory").at("level").text() != "calm")
        || matches!(disk_level(row.at("disk")), "low" | "critical")
}

/// 🧮️ Folds a detail report to the summary; `rows` bounds the run rows.
pub fn summarize_report(report: &Json, rows: usize) -> Json {
    let summary_policy = &policy()["summary"];
    let cap = |key: &str| summary_policy[key].as_u64().unwrap_or(0) as usize;
    let mut memory = report.at("memory").clone();
    if let Json::Obj(entries) = &mut memory { entries.retain(|(key, _)| key != "warden"); }
    let runs = obj! {
        "count" => report.at("runs").list().len(),
        "rows" => Json::arr(report.at("runs").list().iter().take(rows).map(|run| {
            let mut row = obj! {"pid" => run.at("pid").clone(), "state" => run.at("state").clone(), "who" => run_who(run), "what" => run_what(run)};
            if run.is_defined("phase") { row.set("phase", Json::from(cut(run.at("phase").text(), cap("phaseCharacters")))); }
            for key in ["done", "total", "etaSeconds"] { if run.is_defined(key) { row.set(key, run.at(key).clone()); } }
            row.set("ageSeconds", run.at("ageSeconds").clone());
            if run.is_defined("priority") { row.set("priority", run.at("priority").clone()); }
            if run.is_defined("waitingFor") { row.set("waiting", obj! {"kind" => run.at("waitingFor").at("kind").clone(), "waitedSeconds" => run.at("waitingFor").at("waitedSeconds").clone()}); }
            row
        })),
    };
    let graph = report.at("queues").at("graph");
    let queues = obj! {
        "graph" => obj! {"builder" => graph.at("builder").clone(), "computers" => graph.at("computers").clone(), "slots" => graph.at("slots").clone(), "waiting" => graph.at("waiting").clone(), "longestWaitSeconds" => graph.at("longestWaitSeconds").clone()},
        "capacity" => obj! {"grants" => report.at("queues").at("capacity").at("grants").clone(), "waiters" => report.at("queues").at("capacity").at("waiters").list().len(), "floorMegabytes" => report.at("queues").at("capacity").at("floorMegabytes").clone(), "spareMegabytes" => report.at("queues").at("capacity").at("spareMegabytes").clone()},
        "leases" => Json::arr(report.at("queues").at("leases").list().iter().map(|queue| obj! {"resource" => queue.at("resource").clone(), "class" => queue.at("class").clone(), "holders" => queue.at("holders").list().len(), "waiters" => queue.at("waiters").list().len(), "longestWaitSeconds" => n(queue.at("waiters").list().iter().map(|row| row.at("waitedSeconds").num()).fold(0.0, f64::max))})),
        "leasesOmitted" => report.at("queues").at("leasesOmitted").clone(),
    };
    let bazel = report.at("bazel");
    let bazel = obj! {"slots" => bazel.at("slots").clone(), "live" => bazel.at("live").clone(), "held" => bazel.at("held").clone(), "rssMegabytes" => bazel.at("rssMegabytes").clone()};
    let shown = limit(&["findings", "imageShownBasisPoints"]);
    let storage = report.at("storage");
    let storage = obj! {
        "hostFreeBytes" => storage.at("hostFreeBytes").clone(), "hostFreeFloorBytes" => storage.at("hostFreeFloorBytes").clone(), "overBytes" => storage.at("machine").at("overBytes").clone(),
        "fullImages" => Json::arr(storage.at("images").list().iter().filter(|image| image.at("usedBasisPoints").is_number() && image.at("usedBasisPoints").num() >= shown).map(|image| obj! {"id" => image.at("id").clone(), "usedBasisPoints" => image.at("usedBasisPoints").clone()})),
    };
    let sealed = report.at("sealed");
    let sealed = obj! {"mode" => sealed.at("mode").clone(), "entries" => sealed.at("entries").list().len(), "drifted" => sealed.at("drifted").clone(), "blocked" => sealed.at("blocked").clone()};
    let generation = if report.at("generation").is_null() { Json::Null } else {
        let source = report.at("generation");
        obj! {"number" => source.at("number").clone(), "ageSeconds" => source.at("ageSeconds").clone(), "owners" => source.at("owners").clone(), "dirty" => source.at("built").at("dirty").clone(), "verifiedBasisPoints" => if source.at("verified").is_null() { Json::Null } else { source.at("verified").at("basisPoints").clone() }}
    };
    struct Group { id: String, severity: String, subjects: Vec<String>, count: usize, text: String }
    let mut groups: Vec<Group> = Vec::new();
    for finding in report.at("findings").list() {
        let (id, severity) = (finding.at("id").text(), finding.at("severity").text());
        let at = groups.iter().position(|group| group.id == id && group.severity == severity).unwrap_or_else(|| { groups.push(Group { id: id.into(), severity: severity.into(), subjects: vec![], count: 0, text: finding.at("text").text().into() }); groups.len() - 1 });
        groups[at].count += 1;
        let subject = finding.at("subject").text().to_owned();
        if !groups[at].subjects.contains(&subject) { groups[at].subjects.push(subject); }
    }
    let findings = Json::arr(groups.iter().map(|group| obj! {
        "id" => group.id.as_str(), "severity" => group.severity.as_str(), "count" => group.count,
        "subjects" => Json::arr(group.subjects.iter().take(cap("maximumSubjects")).map(|subject| Json::from(subject.as_str()))),
        "more" => group.subjects.len().saturating_sub(cap("maximumSubjects")), "text" => cut(&group.text, cap("textCharacters")),
    }));
    let failed = Json::arr(report.at("sources").list().iter().filter(|row| !row.at("ok").flag()).map(|row| {
        let mut value = obj! {"id" => row.at("id").clone()};
        if row.is_defined("error") { value.set("error", Json::from(cut(row.at("error").text(), cap("textCharacters")))); }
        value
    }));
    let sources = obj! {"count" => report.at("sources").list().len(), "milliseconds" => n(report.at("sources").list().iter().map(|row| row.at("milliseconds").num()).sum()), "failed" => failed};
    let mut result = obj! {"version" => 1, "view" => "summary", "atMs" => report.at("atMs").clone(), "workspace" => report.at("workspace").clone(), "summary" => report.at("summary").clone(), "memory" => memory, "runs" => runs, "queues" => queues, "bazel" => bazel, "storage" => storage, "sealed" => sealed, "generation" => generation};
    if report.is_defined("scheduler") {
        let scheduler = report.at("scheduler");
        result.set("scheduler", obj! {"running" => scheduler.at("running").clone(), "queued" => scheduler.at("queued").clone(), "reservedMegabytes" => scheduler.at("reservedMegabytes").clone(), "budgetMegabytes" => scheduler.at("budgetMegabytes").clone(), "sharedTickets" => scheduler.at("sharedTickets").clone(), "longestWaitSeconds" => scheduler.at("longestWaitSeconds").clone()});
    }
    if report.is_defined("fleet") {
        let fleet = report.at("fleet");
        let machines = fleet.at("machines").list();
        let attention = Json::arr(machines.iter().filter(|machine| {
            machine.at("pressure").text() != "normal" || machine.at("worker").text() == "refusing" || !machine.at("headroom").flag() || machine.is_defined("why")
                || (fleet.is_defined("treeCode") && machine.is_defined("code") && machine.at("code").text() != fleet.at("treeCode").text())
        }).map(|machine| {
            let mut value = obj! {"origin" => machine.at("origin").clone(), "worker" => machine.at("worker").clone(), "pressure" => machine.at("pressure").clone(), "headroom" => machine.at("headroom").clone()};
            if machine.is_defined("why") { value.set("why", machine.at("why").at("code").clone()); }
            if fleet.is_defined("treeCode") && machine.is_defined("code") && machine.at("code").text() != fleet.at("treeCode").text() { value.set("code", machine.at("code").clone()); }
            value
        }));
        let mut value = obj! {"machines" => machines.len()};
        for key in ["queued", "executing", "offloadedIn", "offloadedOut", "refused", "declined", "retried", "cacheHit", "cacheMiss"] { value.set(key, fleet.at(key).clone()); }
        for key in ["treeCode", "cache", "claims"] { if fleet.is_defined(key) { value.set(key, fleet.at(key).clone()); } }
        if fleet.is_defined("keys") {
            let keys = fleet.at("keys");
            value.set("keys", obj! {"origins" => keys.at("origins").clone(), "units" => keys.at("units").clone(), "differing" => keys.at("diffs").list().len(), "dependent" => keys.at("diffs").list().iter().filter(|row| row.at("sameSource").flag()).count()});
        }
        value.set("attention", attention);
        result.set("fleet", value);
    }
    if report.is_defined("workers") {
        let workers = report.at("workers");
        let source = workers.at("rows").list();
        let listed = Json::arr(source.iter().filter(|row| needs(row)).map(|row| {
            let memory = row.at("memory");
            let seen = !memory.is_null() && !memory.at("absent").flag();
            let mut value = obj! {
                "origin" => row.at("origin").clone(), "liveness" => row.at("liveness").clone(), "stage" => row.at("stage").clone(), "stageIndex" => row.at("stageIndex").clone(), "stageCount" => row.at("stageCount").clone(),
                "attempts" => row.at("attempts").clone(), "recordAgeSeconds" => row.at("recordAgeSeconds").clone(),
                "refusal" => if row.at("refusal").is_null() { Json::Null } else { row.at("refusal").at("code").clone() },
                "fault" => row.at("fault").clone(),
                "tree" => if row.has("tree") { row.at("tree").at("verdict").clone() } else { Json::Null },
                "level" => if seen { memory.at("level").clone() } else { Json::Null },
                "availableMegabytes" => if seen { memory.at("availableMegabytes").clone() } else { Json::Null },
                "totalMegabytes" => if seen { memory.at("totalMegabytes").clone() } else { Json::Null },
                "swapUsedMegabytes" => if seen { memory.at("swapUsedMegabytes").clone() } else { Json::Null },
                "failed" => if row.has("recent") { row.at("recent").at("failed").clone() } else { Json::Null },
            };
            if row.has("disk") { value.set("diskFreeBytes", row.at("disk").at("freeBytes").clone()); }
            if row.has("collect") { value.set("collectAgeSeconds", row.at("collect").at("ageSeconds").clone()); value.set("collectFreedBytes", row.at("collect").at("bytes").clone()); }
            value
        }));
        result.set("workers", obj! {"counts" => workers.at("counts").clone(), "rows" => listed, "healthy" => Json::arr(source.iter().filter(|row| !needs(row)).map(|row| row.at("origin").clone()))});
    }
    if report.is_defined("cas") { result.set("cas", report.at("cas").clone()); }
    for key in ["broken", "health"] {
        if report.is_defined(key) {
            let mut value = report.at(key).clone();
            value.set("rows", Json::arr(report.at(key).at("rows").list().iter().filter(|row| row.at("status").text() == "broken").take(10).cloned()));
            result.set(key, value);
        }
    }
    if report.is_defined("retention") { result.set("retention", report.at("retention").clone()); }
    if report.is_defined("offload") {
        let offload = report.at("offload");
        let mut reasons: Vec<(&String, &Json)> = offload.at("reasons").entries().iter().filter(|(_, count)| count.num() > 0.0).map(|(name, count)| (name, count)).collect();
        reasons.sort_by(|left, right| right.1.num().total_cmp(&left.1.num()).then(compare(left.0, right.0)));
        let mut value = obj! {"local" => offload.at("local").clone(), "fleet" => offload.at("fleet").clone(), "out" => offload.at("out").clone(), "refused" => offload.at("refused").clone(), "fellBack" => offload.at("fellBack").clone(), "deadline" => offload.at("deadline").clone(), "lost" => offload.at("lost").clone(), "silent" => offload.at("silent").clone(), "reasons" => Json::Obj(reasons.into_iter().map(|(name, count)| (name.clone(), count.clone())).collect())};
        if offload.is_defined("spool") { value.set("spool", offload.at("spool").clone()); }
        result.set("offload", value);
    }
    if report.is_defined("rates") {
        let rates = report.at("rates");
        let anomalous: Vec<&str> = summary_policy["anomalousMetrics"].as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|row| row.as_str()).collect());
        let mut totals: Vec<(&String, &Json)> = rates.at("fleet").entries().iter().filter(|(_, values)| values.list().iter().any(|value| value.num() > 0.0)).map(|(id, values)| (id, values)).collect();
        totals.sort_by(rate_rank);
        let mut omitted = totals.len() - totals.len().min(cap("maximumFleetMetrics"));
        let mut origins = Json::obj();
        for (origin, metrics) in rates.at("origins").entries() {
            let mut rows: Vec<(&String, &Json)> = metrics.entries().iter().filter(|(id, values)| anomalous.contains(&id.as_str()) && values.list().first().map_or(0.0, Q::num) > 0.0).map(|(id, values)| (id, values)).collect();
            if rows.is_empty() { continue; }
            rows.sort_by(rate_rank);
            origins.set(origin, Json::Obj(rows.iter().take(cap("maximumOriginMetrics")).map(|(id, values)| ((*id).clone(), (*values).clone())).collect()));
            omitted += rows.len().saturating_sub(cap("maximumOriginMetrics"));
        }
        result.set("rates", obj! {"windowsSeconds" => rates.at("windowsSeconds").clone(), "fleet" => Json::Obj(totals.iter().take(cap("maximumFleetMetrics")).map(|(id, values)| ((*id).clone(), (*values).clone())).collect()), "origins" => origins, "omitted" => omitted});
    }
    result.set("findings", findings);
    result.set("sources", sources);
    result
}
