//! 🖨️ Renders the summary and the detail report as compact text lines in the chosen language.
//!
//! @see ../🟦️.ts `formatFleetSummaryV1`, `formatFleetReportV1`

use crate::access::{compare, Q};
use crate::say;
use crate::summary::{run_what, run_who};
use crate::text::{disk_bytes, disk_level, duration, fill, fill_object, gib, limit, metric_label, policy};
use semio_framework_io_ordered_json::Json;
use std::collections::BTreeSet;

/// 🔌️ What the text needs from its surroundings: the local clock and the lines of the sections whose formats other crates own.
pub struct Surroundings<'a> {
    pub clock: &'a dyn Fn(f64) -> String,
    pub section: &'a dyn Fn(&str, &Json, &str, usize) -> Vec<String>,
}

fn counter(row: &Json) -> String {
    if !row.is_defined("done") { String::new() } else if !row.is_defined("total") { format!(" {}", row.at("done").show()) } else { format!(" {}/{}", row.at("done").show(), row.at("total").show()) }
}

fn pct(value: &Json) -> String { if value.is_null() { "?".into() } else { ((value.num() / 100.0).floor() as i64).to_string() } }

fn memory_line(language: &str, memory: &Json) -> String {
    if memory.at("sampleAgeSeconds").is_null() {
        say!(language, "memoryNone", admitted = memory.at("admittedMegabytes"), observed = memory.at("observedMegabytes"), grants = memory.at("grants"))
    } else {
        say!(language, "memory", age = duration(language, memory.at("sampleAgeSeconds").num()), admitted = memory.at("admittedMegabytes"), observed = memory.at("observedMegabytes"), grants = memory.at("grants"),
            available = memory.at("availableMegabytes"), total = memory.at("totalMegabytes"), spare = memory.at("spareMegabytes"), floor = memory.at("floorMegabytes"), pressure = memory.at("pressure"),
            swap = memory.at("swapUsedMegabytes").show_or("n/a"), load = memory.at("load").show_or("n/a"))
    }
}

/// 🖨️ The summary as text lines.
pub fn format_summary(language: &str, summary: &Json, around: &Surroundings<'_>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let memory = summary.at("memory");
    let counts = summary.at("summary");
    let duration = |seconds: &Json| duration(language, seconds.num());
    lines.push(say!(language, "header", time = (around.clock)(summary.at("atMs").num()), running = counts.at("running"), blocked = counts.at("blocked"), waiting = counts.at("waiting"), alerts = counts.at("alerts"), warnings = counts.at("warnings")));
    lines.push(memory_line(language, memory));
    let runs = summary.at("runs");
    if runs.at("count").num() == 0.0 { lines.push(fill(language, "runsNone", &[])); } else {
        lines.push(say!(language, "runsHeader", count = runs.at("count"), shown = runs.at("rows").list().len()));
        for run in runs.at("rows").list() {
            lines.push(say!(language, "summary.run", pid = run.at("pid"), state = fill(language, &format!("state.{}", run.at("state").text()), &[]), who = run.at("who"), what = run.at("what"),
                progress = if run.is_defined("phase") { say!(language, "progress", phase = run.at("phase"), counter = counter(run)) } else { String::new() },
                age = duration(run.at("ageSeconds")),
                waiting = if run.is_defined("waiting") { say!(language, "summary.run.waiting", kind = run.at("waiting").at("kind"), waited = duration(run.at("waiting").at("waitedSeconds"))) } else { String::new() }));
        }
    }
    let queues = summary.at("queues");
    let builder = queues.at("graph").at("builder");
    lines.push(say!(language, "summary.queues", graph = queues.at("graph").at("waiting"), longest = duration(queues.at("graph").at("longestWaitSeconds")),
        builder = if builder.is_null() { "-".to_owned() } else { format!("pid {}{}", builder.at("pid").show(), if builder.is_defined("phase") { format!(" {}{}", builder.at("phase").show(), counter(builder)) } else { String::new() }) },
        capacity = queues.at("capacity").at("waiters"), spare = queues.at("capacity").at("spareMegabytes"), leases = queues.at("leases").list().len() as f64 + queues.at("leasesOmitted").num()));
    for queue in queues.at("leases").list() {
        lines.push(say!(language, "summary.lease", resource = queue.at("resource"), holders = queue.at("holders"), waiters = queue.at("waiters"), longest = duration(queue.at("longestWaitSeconds"))));
    }
    if summary.is_defined("scheduler") { lines.push(scheduler_line(language, summary.at("scheduler"))); }
    if summary.is_defined("fleet") {
        let fleet = summary.at("fleet");
        lines.push(fill_object(language, "fleet", fleet));
        if fleet.is_defined("cache") { lines.push(fill_object(language, "fleet.cache", fleet.at("cache"))); }
        if fleet.is_defined("claims") { lines.push(say!(language, "fleet.claims", active = fleet.at("claims").at("active"), waiting = fleet.at("claims").at("waiting"), oldest = duration(fleet.at("claims").at("oldestSeconds")))); }
        if fleet.is_defined("keys") && fleet.at("keys").at("differing").num() > 0.0 { lines.push(fill_object(language, "summary.keys", fleet.at("keys"))); }
        for machine in fleet.at("attention").list() {
            let why = if !machine.is_defined("why") || machine.at("why").text() == "no-headroom" { String::new() } else { format!(" ({})", machine.at("why").text()) };
            lines.push(say!(language, "summary.machine", origin = machine.at("origin"), worker = machine.at("worker"), pressure = machine.at("pressure"),
                headroom = if machine.at("headroom").flag() { String::new() } else { fill(language, "fleet.noheadroom", &[]) }, why = why,
                code = if machine.is_defined("code") { format!(" code {}", machine.at("code").text()) } else { String::new() }));
        }
    }
    if summary.is_defined("workers") {
        let workers = summary.at("workers");
        lines.push(fill_object(language, "workers", workers.at("counts")));
        for row in workers.at("rows").list() {
            let mut parts: Vec<String> = Vec::new();
            if !row.at("refusal").is_null() { parts.push(row.at("refusal").text().to_owned()); }
            if !row.at("fault").is_null() { parts.push(say!(language, "summary.fault", fault = row.at("fault").text())); }
            if !row.at("tree").is_null() { parts.push(say!(language, "summary.tree", verdict = fill(language, &format!("workers.tree.verdict.{}", row.at("tree").text()), &[]))); }
            if !row.at("level").is_null() { parts.push(say!(language, "summary.level", level = fill(language, &format!("workers.level.{}", row.at("level").text()), &[]), available = row.at("availableMegabytes"), swap = row.at("swapUsedMegabytes").show_or("?"))); }
            if !row.at("failed").is_null() && row.at("failed").num() != 0.0 { parts.push(say!(language, "summary.failed", count = row.at("failed"))); }
            if row.is_defined("diskFreeBytes") { parts.push(say!(language, "summary.disk", free = disk_bytes(row.at("diskFreeBytes").num()))); }
            if row.is_defined("collectAgeSeconds") { parts.push(say!(language, "summary.collect", age = duration(row.at("collectAgeSeconds")), freed = disk_bytes(row.at("collectFreedBytes").num()))); }
            parts.retain(|part| !part.is_empty());
            lines.push(say!(language, "summary.worker", origin = row.at("origin"), state = fill(language, &format!("workers.state.{}", state_key(row)), &[("withheld", withheld_text(row))]), stage = row.at("stage").show_or("-"), index = row.at("stageIndex"), count = row.at("stageCount"),
                attempts = row.at("attempts"), record = if row.at("recordAgeSeconds").is_null() { "-".to_owned() } else { duration(row.at("recordAgeSeconds")) },
                detail = if parts.is_empty() { String::new() } else { format!("; {}", parts.join("; ")) }));
        }
        if !workers.at("healthy").list().is_empty() { lines.push(say!(language, "summary.healthy", list = workers.at("healthy").list().iter().map(Q::text).collect::<Vec<_>>().join(" "))); }
    }
    if summary.is_defined("cas") { lines.push(cas_line(language, summary.at("cas"))); }
    if summary.is_defined("offload") {
        let offload = summary.at("offload");
        lines.push(fill_object(language, "offload", offload));
        let shown = policy()["summary"]["maximumReasonsShown"].as_u64().unwrap_or(0) as usize;
        let reasons: Vec<String> = offload.at("reasons").entries().iter().take(shown).map(|(name, count)| format!("{name} {}", count.show())).collect();
        if !reasons.is_empty() { lines.push(say!(language, "summary.reasons", list = reasons.join(", "))); }
    }
    if summary.is_defined("rates") && (!summary.at("rates").at("fleet").entries().is_empty() || !summary.at("rates").at("origins").entries().is_empty()) {
        let rates = summary.at("rates");
        lines.push(say!(language, "rates", windows = rates.at("windowsSeconds").list().iter().map(|value| duration(value)).collect::<Vec<_>>().join(" / ")));
        for (id, values) in rates.at("fleet").entries() {
            lines.push(say!(language, "summary.rate", label = metric_label(id, language), values = values.list().iter().map(Q::show).collect::<Vec<_>>().join(" / ")));
        }
        for (origin, metrics) in rates.at("origins").entries() {
            lines.push(say!(language, "summary.rate.origin", origin = origin, list = metrics.entries().iter().map(|(id, values)| format!("{id} {}", values.list().iter().map(Q::show).collect::<Vec<_>>().join("/"))).collect::<Vec<_>>().join(", ")));
        }
        if rates.at("omitted").num() > 0.0 { lines.push(say!(language, "summary.rate.omitted", count = rates.at("omitted"))); }
    }
    let (bazel, storage, sealed, generation) = (summary.at("bazel"), summary.at("storage"), summary.at("sealed"), summary.at("generation"));
    lines.push(say!(language, "bazel", live = bazel.at("live"), rss = bazel.at("rssMegabytes"), held = bazel.at("held"), slots = bazel.at("slots")));
    let images = storage.at("fullImages").list();
    lines.push(say!(language, "summary.storage", free = if storage.at("hostFreeBytes").is_null() { "n/a".to_owned() } else { gib(storage.at("hostFreeBytes").num()) }, floor = gib(storage.at("hostFreeFloorBytes").num()), over = gib(storage.at("overBytes").num()),
        images = if images.is_empty() { String::new() } else { format!("; {}", images.iter().map(|image| format!("{} {} %", image.at("id").text(), (image.at("usedBasisPoints").num() / 100.0).floor())).collect::<Vec<_>>().join(", ")) }));
    lines.push(say!(language, "sealed", mode = sealed.at("mode"), count = sealed.at("entries"), drifted = sealed.at("drifted"), blocked = sealed.at("blocked")));
    lines.push(if generation.is_null() { fill(language, "generationNone", &[]) } else {
        say!(language, "summary.generation", number = generation.at("number"), age = if generation.at("ageSeconds").is_null() { "?".to_owned() } else { duration(generation.at("ageSeconds")) }, owners = generation.at("owners"), dirty = generation.at("dirty"), percent = pct(generation.at("verifiedBasisPoints")))
    });
    if !summary.at("findings").list().is_empty() {
        lines.push(fill(language, "findingsHeader", &[]));
        for finding in summary.at("findings").list() {
            let severity = fill(language, &format!("severity.{}", finding.at("severity").text()), &[]);
            lines.push(if finding.at("count").num() == 1.0 { say!(language, "finding", severity = severity, text = finding.at("text")) } else {
                let more = if finding.at("more").num() > 0.0 { format!(" +{}", finding.at("more").show()) } else { String::new() };
                say!(language, "summary.finding", severity = severity, count = finding.at("count"), text = finding.at("text"), subjects = format!("{}{more}", finding.at("subjects").list().iter().map(Q::text).collect::<Vec<_>>().join(", ")))
            });
        }
    }
    let sources = summary.at("sources");
    lines.push(if sources.at("failed").list().is_empty() { say!(language, "sources", count = sources.at("count"), milliseconds = sources.at("milliseconds")) } else {
        say!(language, "sourcesFailed", failed = sources.at("failed").list().len(), count = sources.at("count"), list = sources.at("failed").list().iter().map(|row| row.at("id").text()).collect::<Vec<_>>().join(", "))
    });
    lines.push(fill(language, "summary.hint", &[]));
    lines
}


fn scheduler_line(language: &str, scheduler: &Json) -> String {
    let longest = if scheduler.at("longestWaitSeconds").num() > 0.0 { say!(language, "scheduler.longest", waited = duration(language, scheduler.at("longestWaitSeconds").num())) } else { String::new() };
    say!(language, "scheduler", running = scheduler.at("running"), queued = scheduler.at("queued"), reserved = scheduler.at("reservedMegabytes"), budget = scheduler.at("budgetMegabytes"), shared = scheduler.at("sharedTickets"), longest = longest)
}

fn cas_line(language: &str, cas: &Json) -> String {
    say!(language, "cas", used = if cas.at("usedBytes").is_null() { "n/a".to_owned() } else { gib(cas.at("usedBytes").num()) }, effective = gib(cas.at("effectiveCapBytes").num()), percent = pct(cas.at("usedBasisPoints")),
        cap = gib(cas.at("capBytes").num()), high = gib(cas.at("highWatermarkBytes").num()), low = gib(cas.at("lowWatermarkBytes").num()))
}

fn reasons(counts: &Json, drop_zero: bool) -> String {
    let mut rows: Vec<(&String, f64)> = counts.entries().iter().map(|(name, count)| (name, count.num())).filter(|(_, count)| !drop_zero || *count > 0.0).collect();
    rows.sort_by(|left, right| right.1.total_cmp(&left.1).then(compare(left.0, right.0)));
    rows.iter().map(|(name, count)| format!("{name} {}", Json::from(*count).show())).collect::<Vec<_>>().join(", ")
}

/// 🖨️ The detail report as text lines; `sections` (names of the report) restricts the output to those sections.
pub fn format_report(language: &str, report: &Json, rows_limit: usize, sections: Option<&BTreeSet<String>>, around: &Surroundings<'_>) -> Vec<String> {
    let want = |name: &str| sections.is_none_or(|set| set.contains(name));
    let duration = |seconds: &Json| duration(language, seconds.num());
    let mut lines: Vec<String> = Vec::new();
    let memory = report.at("memory");
    let summary = report.at("summary");
    let estimate = |seconds: &Json| if seconds.is_null() { String::new() } else { say!(language, "estimate", estimate = duration(seconds)) };
    if want("summary") { lines.push(say!(language, "header", time = (around.clock)(report.at("atMs").num()), running = summary.at("running"), blocked = summary.at("blocked"), waiting = summary.at("waiting"), alerts = summary.at("alerts"), warnings = summary.at("warnings"))); }
    if want("memory") { lines.push(memory_line(language, memory)); }
    let warden = memory.at("warden");
    if want("memory") && !warden.is_null() && !warden.at("absent").flag() {
        lines.push(say!(language, "memory.warden", origin = warden.at("origin"), level = fill(language, &format!("workers.level.{}", warden.at("level").text()), &[]), mode = fill(language, &format!("workers.mode.{}", warden.at("mode").text()), &[]),
            available = warden.at("availableMegabytes"), swap = warden.at("swapUsedMegabytes").show_or("?"), swapOut = warden.at("swapOutMegabytesPerSecond").show_or("?"), compressed = warden.at("compressedMegabytes").show_or("?"),
            pressure = warden.at("pressure"), suspended = warden.at("counters").at("suspended"), resumed = warden.at("counters").at("resumed"), cancelled = warden.at("counters").at("cancelled")));
    }
    let runs = report.at("runs").list();
    if want("runs") {
        if runs.is_empty() { lines.push(fill(language, "runsNone", &[])); } else {
            lines.push(say!(language, "runsHeader", count = runs.len(), shown = runs.len().min(rows_limit)));
            for run in runs.iter().take(rows_limit) {
                let waiting_for = run.at("waitingFor");
                let eta = if run.is_defined("etaSeconds") { say!(language, "eta", eta = duration(run.at("etaSeconds"))) } else if run.at("etaOverdue").flag() { fill(language, "etaOverdue", &[]) } else { String::new() };
                let memory = run.at("memory");
                lines.push(say!(language, "run", pid = run.at("pid"), state = fill(language, &format!("state.{}", run.at("state").text()), &[]), who = run_who(run), what = run_what(run),
                    progress = if run.is_defined("phase") { say!(language, "progress", phase = run.at("phase"), counter = counter(run)) } else { String::new() },
                    eta = eta, age = duration(run.at("ageSeconds")),
                    priority = fill(language, &format!("priority.{}", if run.is_defined("priority") { run.at("priority").text() } else { "unknown" }), &[]),
                    code = fill(language, &format!("code.{}", if run.at("implementation").is_defined("freshness") { run.at("implementation").at("freshness").text() } else { "unknown" }), &[]),
                    memory = if memory.at("admittedMegabytes").is_null() { fill(language, "memoryPairNone", &[]) } else { say!(language, "memoryPair", admitted = memory.at("admittedMegabytes"), observed = memory.at("observedMegabytes").show_or("?")) },
                    waiting = if run.is_defined("waitingFor") { fill(language, &format!("waiting.{}", waiting_for.at("kind").text()), &[("waited", duration(waiting_for.at("waitedSeconds"))), ("subject", waiting_for.at("subject").show()), ("estimate", estimate(waiting_for.at("estimatedWaitSeconds")))]) } else { String::new() }));
            }
        }
    }
    let shown = limit(&["queues", "maximumWaitersShown"]) as usize;
    if want("queues") {
        lines.push(fill(language, "queuesHeader", &[]));
        let (graph, capacity) = (report.at("queues").at("graph"), report.at("queues").at("capacity"));
        let longest = if graph.at("longestWaitSeconds").num() > 0.0 { say!(language, "queue.longest", waited = duration(graph.at("longestWaitSeconds"))) } else { String::new() };
        let builder = graph.at("builder");
        if !builder.is_null() {
            lines.push(say!(language, "queue.graph", pid = builder.at("pid"), phase = builder.at("phase").show_or("-"), counter = counter(builder), held = duration(builder.at("heldSeconds")),
                eta = if builder.at("etaSeconds").is_null() { String::new() } else { say!(language, "eta", eta = duration(builder.at("etaSeconds"))) },
                computers = graph.at("computers"), slots = graph.at("slots"), waiting = graph.at("waiting"), longest = longest, estimate = estimate(graph.at("estimatedWaitSeconds"))));
        } else {
            lines.push(say!(language, "queue.graphIdle", computers = graph.at("computers"), waiting = graph.at("waiting"), longest = longest));
        }
        lines.push(say!(language, "queue.capacity", grants = capacity.at("grants"), waiters = capacity.at("waiters").list().len(), spare = capacity.at("spareMegabytes"), floor = capacity.at("floorMegabytes")));
        for row in capacity.at("waiters").list().iter().take(shown) {
            lines.push(say!(language, "queue.capacityWaiter", position = row.at("position"), pid = row.at("pid"), operation = row.at("operation"), need = row.at("needMegabytes"), waited = duration(row.at("waitedSeconds")), reason = row.at("reasonText"), estimate = estimate(row.at("estimatedWaitSeconds"))));
        }
        for queue in report.at("queues").at("leases").list() {
            let holders = if queue.at("holders").list().is_empty() { fill(language, "queue.leaseNoHolder", &[]) } else {
                queue.at("holders").list().iter().map(|holder| say!(language, "queue.leaseHolder", pid = holder.at("pid"), mode = holder.at("mode"), held = duration(holder.at("heldSeconds")),
                    eta = if holder.at("etaSeconds").is_null() { String::new() } else { say!(language, "eta", eta = duration(holder.at("etaSeconds"))) })).collect::<Vec<_>>().join("; ")
            };
            lines.push(say!(language, "queue.lease", resource = queue.at("resource"), class = queue.at("class"), holders = holders));
            for waiter in queue.at("waiters").list().iter().take(shown) {
                lines.push(say!(language, "queue.leaseWaiter", position = waiter.at("position").show_or("?"), pid = waiter.at("pid"), mode = waiter.at("mode"), waited = duration(waiter.at("waitedSeconds")), estimate = estimate(waiter.at("estimatedWaitSeconds"))));
            }
        }
        if report.at("queues").at("leasesOmitted").num() > 0.0 { lines.push(say!(language, "queue.leasesOmitted", count = report.at("queues").at("leasesOmitted"))); }
    }
    if want("scheduler") && report.is_defined("scheduler") {
        let scheduler = report.at("scheduler");
        lines.push(scheduler_line(language, scheduler));
        let jobs = scheduler.at("jobs").list();
        for job in jobs.iter().filter(|row| !row.is_defined("position")).take(shown) {
            lines.push(say!(language, "scheduler.run", key = job.at("key"), agents = job.at("agents").list().iter().map(Q::text).collect::<Vec<_>>().join(","), reserve = job.at("reserveMegabytes"), run = duration(&Json::from(job.at("runSeconds").num())),
                progress = if job.has("progress") { fill_object(language, "scheduler.progress", job.at("progress")) } else { String::new() }, stopping = if job.at("stopping").flag() { fill(language, "scheduler.stopping", &[]) } else { String::new() }));
        }
        for job in jobs.iter().filter(|row| row.is_defined("position")).take(shown) {
            lines.push(say!(language, "scheduler.queued", position = job.at("position"), key = job.at("key"), agents = job.at("agents").list().iter().map(Q::text).collect::<Vec<_>>().join(","), reserve = job.at("reserveMegabytes"), priority = job.at("priority"), depth = job.at("depth"), waited = duration(job.at("waitedSeconds"))));
        }
        for agent in scheduler.at("agents").list().iter().take(shown) { lines.push(fill_object(language, "scheduler.agent", agent)); }
    }
    if want("fleet") && report.is_defined("fleet") { fleet_lines(language, report.at("fleet"), &mut lines); }
    if want("workers") && report.is_defined("workers") { worker_lines(language, report.at("workers"), &mut lines); }
    if want("cas") && report.is_defined("cas") {
        let cas = report.at("cas");
        lines.push(cas_line(language, cas));
        if cas.is_defined("reserve") {
            let distance = cas.at("reserve").at("distanceBytes").num();
            lines.push(say!(language, if distance < 0.0 { "cas.reserveBreached" } else { "cas.reserve" }, reserve = gib(cas.at("reserve").at("reserveBytes").num()), free = gib(cas.at("reserve").at("freeBytes").num()), distance = gib(distance.abs())));
            if cas.at("reserve").is_defined("keepFreeBytes") { lines.push(say!(language, "cas.keepFree", keep = gib(cas.at("reserve").at("keepFreeBytes").num()))); }
        }
        let (leases, last) = (cas.at("leases"), cas.at("lastCollection"));
        lines.push(say!(language, "cas.leases", leased = leases.at("leased"), leasedGib = if leases.at("leasedBytes").is_null() { "?".to_owned() } else { gib(leases.at("leasedBytes").num()) }, expired = leases.at("expired"),
            expiredGib = if leases.at("expiredBytes").is_null() { "?".to_owned() } else { gib(leases.at("expiredBytes").num()) },
            collection = if last.is_null() { fill(language, "cas.neverCollected", &[]) } else { say!(language, "cas.collected", age = duration(last.at("ageSeconds")), gib = gib(last.at("bytes").num())) }));
    }
    if want("broken") && report.is_defined("broken") { lines.extend((around.section)("broken", report.at("broken"), language, rows_limit)); }
    if want("health") && report.is_defined("health") { lines.extend((around.section)("health", report.at("health"), language, rows_limit)); }
    if want("retention") {
        let retention = report.at("retention");
        if report.is_defined("retention") && retention.is_null() { lines.push(fill(language, "retention.none", &[])); }
        else if report.is_defined("retention") {
            lines.push(say!(language, "retention", mode = retention.at("mode"),
                swept = if retention.at("ageSeconds").is_null() { fill(language, "retention.neverSwept", &[]) } else { say!(language, "retention.swept", age = duration(retention.at("ageSeconds"))) },
                entries = retention.at("entries"), judged = retention.at("judged"), stale = retention.at("stale"), unreached = retention.at("unreached"), undeclared = retention.at("undeclared"), retired = retention.at("retired")));
            if retention.at("stale").num() > 0.0 { lines.push(say!(language, "retention.stale", reasons = reasons(retention.at("staleByReason"), false))); }
            if !retention.at("refused").entries().is_empty() { lines.push(say!(language, "retention.refused", reasons = reasons(retention.at("refused"), false))); }
        }
    }
    if want("offload") && report.is_defined("offload") {
        let offload = report.at("offload");
        lines.push(fill_object(language, "offload", offload));
        let list = reasons(offload.at("reasons"), true);
        if !list.is_empty() { lines.push(say!(language, "summary.reasons", list = list)); }
        if offload.is_defined("spool") { lines.push(say!(language, "offload.spool", depth = offload.at("spool").at("depth"), bound = offload.at("spool").at("bound"))); }
        for build in offload.at("builds").list().iter().take(shown) { lines.push(fill_object(language, "offload.build", build)); }
    }
    if want("rates") && report.is_defined("rates") && !report.at("rates").at("fleet").entries().is_empty() {
        let rates = report.at("rates");
        lines.push(say!(language, "rates", windows = rates.at("windowsSeconds").list().iter().map(|value| duration(value)).collect::<Vec<_>>().join(" / ")));
        for id in policy()["rates"]["metrics"].as_array().into_iter().flatten().filter_map(|row| row.as_str()) {
            let values = rates.at("fleet").at(id);
            if rates.at("fleet").is_defined(id) && values.list().iter().any(|value| value.num() > 0.0) {
                lines.push(say!(language, "rates.row", label = metric_label(id, language), values = values.list().iter().map(Q::show).collect::<Vec<_>>().join(" / "), origins = rates.at("origins").entries().iter().filter(|(_, row)| row.is_defined(id)).count()));
            }
        }
    }
    let bazel = report.at("bazel");
    if want("bazel") {
        lines.push(say!(language, "bazel", live = bazel.at("live"), rss = bazel.at("rssMegabytes"), held = bazel.at("held"), slots = bazel.at("slots")));
        for server in bazel.at("servers").list().iter().filter(|row| row.at("live").flag()) {
            lines.push(say!(language, "bazelServer", slot = server.at("slot"), pid = server.at("pid"), rss = server.at("treeMegabytes").show_or("?"),
                state = if server.at("held").flag() { say!(language, "bazel.held", holder = server.at("holderPid")) } else { fill(language, "bazel.idle", &[]) }));
        }
    }
    let storage = report.at("storage");
    if want("storage") {
        let machine = storage.at("machine");
        lines.push(say!(language, "storage", free = if storage.at("hostFreeBytes").is_null() { "n/a".to_owned() } else { gib(storage.at("hostFreeBytes").num()) }, floor = gib(storage.at("hostFreeFloorBytes").num()), used = gib(machine.at("usedBytes").num()),
            effective = gib(machine.at("effectiveTotalBytes").num()), over = gib(machine.at("overBytes").num()), evict = gib(machine.at("evictBytes").num()), source = machine.at("source")));
        for image in storage.at("images").list().iter().filter(|row| row.at("usedBasisPoints").is_number() && row.at("usedBasisPoints").num() >= limit(&["findings", "imageShownBasisPoints"])) {
            lines.push(say!(language, "storageImage", id = image.at("id"), used = gib(image.at("usedBytes").num()), capacity = gib(image.at("capacityBytes").num()), percent = (image.at("usedBasisPoints").num() / 100.0).floor()));
        }
    }
    let sealed = report.at("sealed");
    if want("sealed") {
        lines.push(say!(language, "sealed", mode = sealed.at("mode"), count = sealed.at("entries").list().len(), drifted = sealed.at("drifted"), blocked = sealed.at("blocked")));
        for entry in sealed.at("entries").list() {
            let fresh = match entry.at("fresh") { Json::Bool(flag) => flag.to_string(), _ => "null".to_owned() };
            lines.push(say!(language, "sealedEntry", entry = entry.at("entry"), digest = entry.at("digest"), age = duration(entry.at("ageSeconds")), files = entry.at("files"), freshness = fill(language, &format!("fresh.{fresh}"), &[("changed", entry.at("changed").show())])));
        }
    }
    if want("generation") {
        let generation = report.at("generation");
        if generation.is_null() { lines.push(fill(language, "generationNone", &[])); } else {
            let verified = generation.at("verified");
            lines.push(say!(language, "generation", number = generation.at("number"), kind = generation.at("built").at("kind"), age = if generation.at("ageSeconds").is_null() { "?".to_owned() } else { duration(generation.at("ageSeconds")) },
                dirty = generation.at("built").at("dirty"), covered = if verified.is_null() { Json::Int(0) } else { verified.at("covered").clone() }, count = if verified.is_null() { generation.at("owners").clone() } else { verified.at("count").clone() },
                percent = if verified.is_null() { 0.0 } else { (verified.at("basisPoints").num() / 100.0).floor() }, verified = if verified.is_null() { "?".to_owned() } else { duration(verified.at("ageSeconds")) }));
        }
    }
    if want("findings") && !report.at("findings").list().is_empty() {
        lines.push(fill(language, "findingsHeader", &[]));
        for finding in report.at("findings").list() { lines.push(say!(language, "finding", severity = fill(language, &format!("severity.{}", finding.at("severity").text()), &[]), text = finding.at("text"))); }
    }
    let failed: Vec<&Json> = report.at("sources").list().iter().filter(|row| !row.at("ok").flag()).collect();
    if want("sources") {
        lines.push(if failed.is_empty() { say!(language, "sources", count = report.at("sources").list().len(), milliseconds = report.at("sources").list().iter().map(|row| row.at("milliseconds").num()).sum::<f64>()) } else {
            say!(language, "sourcesFailed", failed = failed.len(), count = report.at("sources").list().len(), list = failed.iter().map(|row| row.at("id").text()).collect::<Vec<_>>().join(", "))
        });
    }
    lines
}

fn fleet_lines(language: &str, fleet: &Json, lines: &mut Vec<String>) {
    let duration = |seconds: &Json| duration(language, seconds.num());
    let machines = fleet.at("machines").list();
    lines.push(say!(language, "fleet", machines = machines.len(), queued = fleet.at("queued"), executing = fleet.at("executing"), offloadedIn = fleet.at("offloadedIn"), offloadedOut = fleet.at("offloadedOut"), refused = fleet.at("refused"), declined = fleet.at("declined"), retried = fleet.at("retried")));
    for machine in machines {
        let code = if !machine.is_defined("code") { fill(language, "fleet.code.unknown", &[]) } else if !fleet.is_defined("treeCode") { say!(language, "fleet.code.runs", code = machine.at("code")) }
            else if machine.at("code").text() == fleet.at("treeCode").text() { say!(language, "fleet.code.same", code = machine.at("code")) } else { say!(language, "fleet.code.differs", code = machine.at("code"), tree = fleet.at("treeCode")) };
        lines.push(say!(language, "fleet.machine", origin = machine.at("origin"), platform = machine.at("platform"), pressure = machine.at("pressure"), load = machine.at("load").show_or("?"), cores = machine.at("cores"), running = machine.at("running"), queued = machine.at("queued"), worker = machine.at("worker"),
            headroom = format!("{}{code}", if machine.at("headroom").flag() { String::new() } else { fill(language, "fleet.noheadroom", &[]) }),
            offloadedIn = machine.at("offloadedIn"), offloadedOut = machine.at("offloadedOut"), refused = machine.at("refused"), cacheHit = machine.at("cacheHit"), cacheMiss = machine.at("cacheMiss"),
            cacheSkipped = if machine.is_defined("cacheSkipped") { machine.at("cacheSkipped").show() } else { "0".to_owned() }, age = duration(machine.at("ageSeconds"))));
    }
    if fleet.is_defined("keys") {
        let keys = fleet.at("keys");
        let diffs = keys.at("diffs").list();
        let dependent = diffs.iter().filter(|row| row.at("sameSource").flag()).count();
        let mut components: Vec<(&String, f64)> = keys.at("byComponent").entries().iter().map(|(name, count)| (name, count.num())).collect();
        components.sort_by(|left, right| right.1.total_cmp(&left.1).then(compare(left.0, right.0)));
        lines.push(say!(language, "fleet.keys", origins = keys.at("origins"), units = keys.at("units"), differing = diffs.len(), dependent = dependent, components = components.iter().map(|(name, count)| format!("{name} {}", Json::from(*count).show())).collect::<Vec<_>>().join(", ")));
        let cap = limit(&["findings", "maximumKeyDiffsShown"]) as usize;
        for row in diffs.iter().take(cap) {
            lines.push(say!(language, "fleet.keydiff", crate = row.at("crate"), origins = row.at("origins").list().iter().map(Q::text).collect::<Vec<_>>().join(","), components = row.at("differs").list().iter().map(Q::text).collect::<Vec<_>>().join(","),
                source = if row.at("sameSource").flag() { fill(language, "fleet.keysame", &[]) } else { fill(language, "fleet.keyedit", &[]) }));
        }
        for row in diffs.iter().take(cap) {
            for (component, texts) in row.at("values").entries() {
                lines.push(say!(language, "fleet.keyvalue", component = component, texts = texts.entries().iter().map(|(origin, text)| format!("{origin} = {}", text.show())).collect::<Vec<_>>().join(" | ")));
            }
        }
    }
    for machine in machines.iter().filter(|row| row.is_defined("why")) {
        lines.push(say!(language, "fleet.why", origin = machine.at("origin"), worker = machine.at("worker"), reason = machine.at("why").at(language)));
    }
    for machine in machines.iter().filter(|row| row.is_defined("width")) {
        let width = machine.at("width");
        lines.push(say!(language, "fleet.width", origin = machine.at("origin"), count = width.at("count"), limit = width.at("limit"), perFile = width.at("perFileMegabytes"), memory = width.at("memory"), cpu = width.at("cpu"), slots = width.at("slots")));
    }
    if fleet.is_defined("refusals") {
        lines.push(say!(language, "fleet.refusals", causes = fleet.at("refusals").list().iter().map(|row| format!("{} {}", row.at("cause").text(), row.at("count").show())).collect::<Vec<_>>().join(", ")));
    }
    if machines.len() > 1 {
        for machine in machines {
            let platform = machine.at("platform").text();
            if platform.ends_with("-none") { lines.push(say!(language, "fleet.norustc", origin = machine.at("origin"), platform = platform)); }
            else if !machines.iter().any(|other| other.at("origin").text() != machine.at("origin").text() && other.at("platform").text() == platform) {
                let mut others: Vec<&str> = Vec::new();
                for other in machines.iter().filter(|other| other.at("origin").text() != machine.at("origin").text()) { if !others.contains(&other.at("platform").text()) { others.push(other.at("platform").text()); } }
                others.sort_unstable();
                lines.push(say!(language, "fleet.apart", origin = machine.at("origin"), others = others.join(", ")));
            }
        }
    }
    if fleet.is_defined("cache") { lines.push(fill_object(language, "fleet.cache", fleet.at("cache"))); }
    if fleet.is_defined("claims") { lines.push(say!(language, "fleet.claims", active = fleet.at("claims").at("active"), waiting = fleet.at("claims").at("waiting"), oldest = duration(fleet.at("claims").at("oldestSeconds")))); }
}

fn worker_lines(language: &str, workers: &Json, lines: &mut Vec<String>) {
    let duration = |seconds: &Json| duration(language, seconds.num());
    lines.push(fill_object(language, "workers", workers.at("counts")));
    let stale_limit = limit(&["findings", "workerMemoryStaleSeconds"]);
    for row in workers.at("rows").list() {
        let warden = row.at("memory");
        let memory = if warden.is_null() { fill(language, "workers.memory.none", &[]) } else if warden.at("absent").flag() { fill(language, "workers.memory.nowarden", &[]) }
            else if warden.at("ageSeconds").num() > stale_limit { say!(language, "workers.warden.stale", age = duration(warden.at("ageSeconds"))) }
            else { say!(language, "workers.memory", available = warden.at("availableMegabytes"), swap = warden.at("swapUsedMegabytes").show_or("?"), compressed = warden.at("compressedMegabytes").show_or("?"), level = fill(language, &format!("workers.level.{}", warden.at("level").text()), &[]), mode = fill(language, &format!("workers.mode.{}", warden.at("mode").text()), &[]), suspended = warden.at("counters").at("suspended"), resumed = warden.at("counters").at("resumed"), cancelled = warden.at("counters").at("cancelled")) };
        let recent = row.at("recent");
        let recent_text = if recent.is_null() { String::new() } else {
            let parts: Vec<String> = ["ok", "failed", "stalled", "timedOut"].iter().filter(|key| recent.at(key).num() > 0.0).map(|key| fill(language, &format!("workers.recent.{key}"), &[("count", recent.at(key).show())])).collect();
            say!(language, "workers.recent", hours = recent.at("hours"), parts = parts.join(", "), duration = duration(recent.at("seconds")))
        };
        let mapping = row.at("mapping");
        let mapping_text = if mapping.is_null() { String::new() } else {
            let held = if mapping.at("holderKind").is_null() { String::new() } else {
                say!(language, "workers.mapping.holder", kind = fill(language, &format!("workers.mapping.kind.{}", mapping.at("holderKind").text()), &[]), pid = if mapping.at("holderPid").is_null() { Json::Int(0) } else { mapping.at("holderPid").clone() },
                    command = if mapping.at("holderCommand").is_null() { String::new() } else { format!(" ({})", mapping.at("holderCommand").text()) }, held = duration(&Json::from(mapping.at("holderSeconds").num())), queued = if mapping.at("queued").is_null() { Json::Int(0) } else { mapping.at("queued").clone() })
            };
            if mapping.at("waiting").num() > 0.0 {
                say!(language, "workers.mapping.waiting", waiting = mapping.at("waiting"), step = fill(language, &format!("workers.mapping.step.{}", if mapping.at("step").is_null() { "grant" } else { mapping.at("step").text() }), &[]), longest = duration(mapping.at("longestWaitedSeconds")), holder = held,
                    granted = mapping.at("sharedGrants"), waited = duration(mapping.at("sharedWaitedSeconds")), exclusive = duration(mapping.at("exclusiveHeldSeconds")), age = duration(mapping.at("ageSeconds")))
            } else {
                say!(language, "workers.mapping.calm", granted = mapping.at("sharedGrants"), waited = duration(mapping.at("sharedWaitedSeconds")), longest = duration(mapping.at("sharedLongestSeconds")), exclusive = duration(mapping.at("exclusiveHeldSeconds")), age = duration(mapping.at("ageSeconds")))
            }
        };
        let host = row.at("hostName");
        let host_text = if host.is_null() { String::new() } else { say!(language, &format!("workers.host.{}", host.at("state").text()), label = host.at("label").show_or("-"), others = host.at("others").list().iter().map(Q::text).collect::<Vec<_>>().join(", ")) };
        let collect = row.at("collect");
        let collect_text = if collect.is_null() { String::new() } else {
            say!(language, &format!("workers.collect.{}", collect.at("state").text()), age = duration(collect.at("ageSeconds")), freed = disk_bytes(collect.at("bytes").num()), dry = if collect.at("dryRun").flag() { fill(language, "workers.collect.dry", &[]) } else { String::new() })
        };
        let disk = row.at("disk");
        let disk_text = match disk_level(disk) {
            "unknown" => String::new(),
            "stale" => say!(language, "workers.disk.stale", age = duration(disk.at("ageSeconds"))),
            _ => say!(language, "workers.disk", free = disk_bytes(disk.at("freeBytes").num()), total = disk_bytes(disk.at("totalBytes").num()), images = disk_bytes(disk.at("imagesBytes").num()), tickets = disk_bytes(disk.at("ticketOutputBytes").num())),
        };
        let tree = row.at("tree");
        let tree_text = if !row.is_defined("tree") { String::new() } else if tree.is_null() { fill(language, "workers.tree.unknown", &[]) }
            else if tree.at("verdict").text() == "stale" { say!(language, "workers.tree.old", files = tree.at("files")) }
            else if tree.at("files").num() == 0.0 { say!(language, "workers.tree.same", reference = tree.at("reference")) }
            else { say!(language, "workers.tree.differs", reference = tree.at("reference"), files = tree.at("files"), there = tree.at("onlyThere"), here = tree.at("onlyHere"), verdict = fill(language, &format!("workers.tree.verdict.{}", tree.at("verdict").text()), &[]), stale = if tree.at("stale").flag() { fill(language, "workers.tree.stale", &[]) } else { String::new() }) };
        lines.push(say!(language, "workers.row", memory = memory, origin = row.at("origin"), platform = row.at("platform").show_or("-"), state = fill(language, &format!("workers.state.{}", state_key(row)), &[("withheld", withheld_text(row))]), stage = row.at("stage").show_or("-"), index = row.at("stageIndex"), count = row.at("stageCount"), attempts = row.at("attempts"),
            record = if row.at("recordAgeSeconds").is_null() { "-".to_owned() } else { duration(row.at("recordAgeSeconds")) }, machine = if row.at("heartbeatAgeSeconds").is_null() { "-".to_owned() } else { duration(row.at("heartbeatAgeSeconds")) },
            tree = tree_text, mapping = mapping_text, recent = recent_text, host = host_text, disk = disk_text, collect = collect_text,
            refusal = if row.at("refusal").is_null() { String::new() } else { say!(language, "workers.refusal", reason = row.at("refusal").at(language)) },
            fault = if row.at("fault").is_null() { String::new() } else { say!(language, "workers.fault", fault = row.at("fault").text()) }));
    }
}

/// 🏷️ The text key of a worker's state: a ready worker whose tree verdict is `retired` keeps its checkout out of the fleet but still runs offloaded jobs, so the board says `readyRetired` instead of a plain ready.
fn state_key(row: &Json) -> String {
    let liveness = row.at("liveness").text();
    if liveness == "ready" && row.at("tree").at("verdict").text() == "retired" { "readyRetired".to_owned() } else if liveness == "ready" && row.has("degraded") { "readyDegraded".to_owned() } else { liveness.to_string() }
}

/// 🩹️ The capabilities a degraded worker withholds, as one list for the state text.
fn withheld_text(row: &Json) -> String {
    row.at("degraded").at("capabilitiesWithheld").list().iter().map(|item| item.text().to_string()).collect::<Vec<_>>().join(", ")
}
