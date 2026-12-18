import json, pathlib
T = 1800000000000
H = 3600000
MIN = 60000
M = pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/🧫️fixtures/📥️scenarios.json")

def sug(summary, kind="fix", scope="local"):
    return {"summary": summary, "kind": kind, "scope": scope}

def report(origin, at, summary, category, severity, suggestion, agent="w1", **extra):
    return {"origin": origin, "op": "report", "at": at, "agent": agent, "summary": summary, "category": category, "severity": severity, "suggestion": suggestion, **extra}

def confirm(origin, at, blocker, agent="w1", **extra):
    return {"origin": origin, "op": "confirm", "at": at, "agent": agent, "blocker": blocker, **extra}

def triage(origin, at, blocker, decision, agent="coordinator", **extra):
    return {"origin": origin, "op": "triage", "at": at, "agent": agent, "blocker": blocker, "decision": decision, **extra}

def append(origin, kind, data):
    return {"origin": origin, "op": "append", "kind": kind, "data": data}

def raw_report(origin, sequence, at, summary="Raw report", **extra):
    return {"at": at, "origin": origin, "agent": "hand", "blocker": f"{origin}-{sequence}", "summary": summary, "category": "network", "severity": "degrading", "suggestion": sug("Fix it"), "evidence": [], "fingerprint": "a" * 64, **extra}

def raw_stamp(origin, at, blocker, agent="hand", **extra):
    return {"at": at, "origin": origin, "agent": agent, "blocker": blocker, **extra}

def resolve(origin, at, blocker, resolution, agent="w1", **extra):
    return {"origin": origin, "op": "resolve", "at": at, "agent": agent, "blocker": blocker, "resolution": resolution, **extra}

dedupe = {"id": "dedupe", "now": T + 6 * H, "steps": [
    report("g1-m01", T, "Cargo check fails because the target store lock is held", "build", "blocking", sug("Queue builds per lane", "refactor", "fleet"), area="cargo target store", evidence=["lock.log", " "], ticket="26/12/17/X", client="claude-code", llm="sonnet"),
    report("g1-m02", T + H, "The target store lock is held, so cargo check fails", "build", "blocking", sug("Queue builds per lane", "refactor", "fleet"), agent="w2", area="cargo target store"),
    report("g1-m03", T + 2 * H, "Cargo CHECK fails, because target store lock held!", "build", "degrading", sug("Wait for the lock", "process"), agent="w3", area="Cargo Target-Store", detail="second sighting"),
    confirm("g1-m04", T - 2 * H, "g1-m01-1", agent="w4", note="clock behind the reporter"),
    confirm("g1-m01", T + 3 * H, "g1-m02-1", note="seen again"),
    confirm("g1-m01", T + 3 * H, "nope-1"),
    report("g1-m01", T + 3 * H, "   ", "build", "friction", sug("x")),
    report("g1-m01", T + 4 * H, "Cargo check fails because the target store lock is held", "test", "friction", sug("Split the lock", "feature"), area="cargo target store"),
    resolve("g1-m02", T + 4 * H, "g1-m02-1", "Queue landed"),
    report("g1-m02", T + 5 * H, "The target store lock is held, so cargo check fails", "build", "blocking", sug("Queue builds per lane", "refactor", "fleet"), agent="w2", area="cargo target store"),
    report("g1-m01", T + 5 * H + MIN, "Lockfile refresh hangs when the registry mirror is slow", "network", "degrading", sug("Add timeouts"), area="registry mirror"),
    report("g1-m02", T + 5 * H + 2 * MIN, "Slow registry mirror makes the lockfile refresh hang", "network", "degrading", sug("Add timeouts"), agent="w2", area="registry mirror"),
    triage("g1-co", T + 5 * H + 3 * MIN, "g1-m02-4", "duplicate", duplicateOf="g1-m01-4"),
    report("g1-m03", T + 5 * H + 4 * MIN, "Slow registry mirror makes the lockfile refresh hang", "network", "degrading", sug("Add timeouts"), agent="w3", area="registry mirror"),
    confirm("g1-m04", T + 5 * H + 5 * MIN, "g1-m02-4", agent="w4", note="through the duplicate"),
    triage("g1-co", T + 5 * H + 6 * MIN, "g1-m01-4", "duplicate", duplicateOf="g1-m02-4"),
    triage("g1-co", T + 5 * H + 7 * MIN, "g1-m02-4", "duplicate"),
    resolve("g1-m01", T + 5 * H + 8 * MIN, "g1-m01-4", "Timeouts landed"),
    report("g1-m03", T + 5 * H + 9 * MIN, "Slow registry mirror makes the lockfile refresh hang", "network", "degrading", sug("Add timeouts"), agent="w3", area="registry mirror"),
    confirm("g1-m04", T + 5 * H + 10 * MIN, "g1-m02-4", agent="w4"),
], "queries": [{}, {"status": ["open"]}, {"category": "test"}, {"origin": "g1-m03"}, {"limit": 2}, {"status": ["duplicate", "resolved"]}]}

ranking = {"id": "ranking", "now": T + 12 * H, "steps": [
    report("g1-a", T, "Disk full on build host", "capacity", "blocking", sug("Garbage collect caches nightly", "configuration")),
    report("g1-a", T + H, "Replica lag after large checkout", "replica", "degrading", sug("Throttle the replica daemon", "refactor", "fleet"), area="replica daemon"),
    report("g1-b", T + 2 * H, "Confusing error message in repo cli", "tooling", "friction", sug("Reword the message", "documentation")),
    report("g1-b", T - 100 * H, "Flaky integration test of events store", "flaky", "blocking", sug("Pin the clock", "fix", "fleet"), area="events store"),
    confirm("g1-c", T + 3 * H, "g1-a-2"),
    confirm("g1-c", T + 4 * H, "g1-a-2", agent="w9"),
    confirm("g1-c", T + 5 * H, "g1-b-1"),
    triage("g1-a", T + 6 * H, "g1-b-1", "accepted", priority="p1", ticket="26/12/17/REWORD"),
    triage("g1-a", T + 7 * H, "g1-a-2", "accepted", priority="p0"),
    triage("g1-a", T + 8 * H, "g1-b-2", "deferred", note="later"),
    triage("g1-a", T + 9 * H, "g1-a-1", "duplicate", duplicateOf="g1-b-2"),
    triage("g1-a", T + 9 * H, "g1-a-1", "accepted"),
    triage("g1-a", T + 9 * H, "g1-b-2", "duplicate", duplicateOf="g1-b-2"),
    report("g1-a", T + 11 * H, "Untriaged secret leak in logs", "permission", "blocking", sug("Redact tokens", "fix", "fleet")),
    report("g1-d", T - 492 * H, "Stale lockfile warning on checkout", "dependency", "friction", sug("Silence the warning", "documentation")),
], "queries": [{}, {"status": ["accepted", "deferred"]}, {"limit": 3}, {"category": "replica"}, {"category": "dependency"}]}

lifecycle = {"id": "lifecycle", "now": T + 10 * H, "steps": [
    report("g1-m01", T, "Dashboard freezes when the replica is offline", "network", "degrading", sug("Show a stale banner", "feature", "fleet")),
    triage("g1-co", T + H, "g1-m01-1", "rejected", note="not now"),
    triage("g1-co", T + 2 * H, "g1-m01-1", "accepted", priority="p2", ticket="26/12/17/BANNER"),
    triage("g1-co", T + 3 * H, "g1-m01-1", "deferred"),
    triage("g1-co", T + 3 * H, "nope-9", "deferred"),
    confirm("g1-m02", T + 4 * H, "g1-m01-1", agent="w2"),
    triage("g1-co", T + 4 * H, "g1-m01-1", "accepted"),
    report("g1-m01", T + 5 * H, "Dashboard freezes during replica offline periods and hangs", "network", "friction", sug("Show a stale banner", "feature")),
    triage("g1-co", T + 5 * H, "g1-m01-2", "duplicate"),
    triage("g1-co", T + 5 * H, "g1-m01-2", "accepted", priority="p3", duplicateOf="g1-m01-1"),
    resolve("g1-m01", T + 6 * H, "g1-m01-1", " "),
    resolve("g1-m01", T + 6 * H, "g1-m01-1", "Banner shipped", ticket="26/12/17/BANNER"),
    resolve("g1-m01", T + 7 * H, "g1-m01-1", "again"),
    triage("g1-co", T + 7 * H, "g1-m01-1", "rejected"),
    confirm("g1-m02", T + 7 * H, "g1-m01-1", agent="w2"),
    triage("g1-co", T + 8 * H, "g1-m01-2", "duplicate", duplicateOf="g1-m01-1"),
], "queries": [{}, {"status": ["resolved"]}, {"status": ["duplicate", "rejected"]}]}

replay = {"id": "replay", "now": T + 10 * H, "steps": [
    report("g1-m01", T, "Registry mirror times out during fetch", "network", "blocking", sug("Add a fallback mirror", "feature", "fleet")),
    append("g1-m01", "blocker.report", raw_report("g1-m01", 2, T + H, bogus=1)),
    append("g1-m01", "blocker.confirm", raw_stamp("g1-m01", T + H, "G1 bad")),
    append("g1-m01", "blocker.confirm", {"at": T + H, "origin": "g1-m01", "blocker": "g1-m01-1"}),
    append("g1-m02", "blocker.triage", raw_stamp("g1-m02", T + H, "g1-m01-1", decision="accepted")),
    append("g1-m02", "blocker.triage", raw_stamp("g1-m02", T + H, "g1-m01-1", decision="duplicate")),
    append("g1-m02", "blocker.triage", raw_stamp("g1-m02", T + H, "g1-m01-1", decision="rejected", duplicateOf="g1-m01-1")),
    append("g1-m02", "blocker.bogus", {}),
    append("g1-m02", "blocker.confirm", raw_stamp("g1-zz", T + H, "g1-m01-1")),
    append("g1-m02", "blocker.confirm", raw_stamp("g1-m02", T + H, "g1-m01-1", agent="w2", note="seen here too")),
    report("g1-m01", T + 2 * H, "Slow DNS lookup in the cluster", "network", "degrading", sug("Cache lookups")),
    append("g1-co", "blocker.triage", raw_stamp("g1-co", T + 3 * H, "g1-m01-5", decision="duplicate", duplicateOf="g1-m01-5")),
    append("g1-co", "blocker.triage", raw_stamp("g1-co", T + 3 * H + MIN, "g1-m01-5", decision="duplicate", duplicateOf="g1-nope-9")),
    triage("g1-co", T + 3 * H + 2 * MIN, "g1-m01-5", "duplicate", duplicateOf="g1-m01-1"),
    append("g1-co", "blocker.triage", raw_stamp("g1-co", T + 4 * H, "g1-m01-1", decision="duplicate", duplicateOf="g1-m01-5")),
    append("g1-co", "blocker.report", raw_report("g1-co", 99, T + 4 * H)),
    append("g1-co", "blocker.resolve", raw_stamp("g1-co", T + 4 * H, "g1-m01-77", resolution="gone")),
    append("g1-m01", "blocker.report", raw_report("g1-m01", 6, T + 5 * H, summary="Hand appended report")),
    report("g1-m02", T + 6 * H, "Registry mirror times out during fetch", "network", "degrading", sug("Add a fallback mirror"), agent="w2"),
    confirm("g1-m03", T + 7 * H, "g1-m01-5", agent="w3"),
], "queries": [{}, {"status": ["duplicate"]}, {"origin": "g1-m02"}]}

rollup = {"id": "rollup", "now": T + 10 * H, "steps": [
    report("g1-m01", T, "Fleet readiness probe times out", "build", "blocking", sug("Cache the probe", "refactor", "fleet"), area="readiness"),
    report("g1-m02", T + H, "Readiness check stalls on startup", "tooling", "degrading", sug("Cache the probe"), agent="w2", area="startup"),
    report("g1-m03", T + 2 * H, "Worker never reaches ready state", "replica", "friction", sug("Cache the probe"), agent="w3", area="ready"),
    report("g1-m04", T + 3 * H, "Readiness probe flakes during warmup", "flaky", "friction", sug("Cache the probe"), agent="w4", area="warmup"),
    confirm("g1-m02", T + 4 * H, "g1-m02-1", agent="w2b"),
    confirm("g1-m03", T + 5 * H, "g1-m03-1", agent="w3"),
    triage("g1-co", T + 6 * H, "g1-m02-1", "duplicate", duplicateOf="g1-m01-1"),
    triage("g1-co", T + 6 * H, "g1-m03-1", "duplicate", duplicateOf="g1-m01-1"),
    triage("g1-co", T + 6 * H, "g1-m04-1", "duplicate", duplicateOf="g1-m01-1"),
    report("g1-m05", T + 7 * H, "Chain head reports a stuck probe", "other", "friction", sug("Fix chain"), agent="w5", area="chain-b"),
    report("g1-m06", T + 8 * H, "Chain middle reports a hung probe", "other", "friction", sug("Fix chain"), agent="w6", area="chain-c"),
    report("g1-m07", T + 8 * H, "Chain target reports a dead probe", "other", "degrading", sug("Fix chain", "fix", "fleet"), agent="w7", area="chain-a"),
    confirm("g1-m06", T + 9 * H, "g1-m06-1", agent="w6"),
    triage("g1-co", T + 9 * H + MIN, "g1-m05-1", "duplicate", duplicateOf="g1-m06-1"),
    triage("g1-co", T + 9 * H + 2 * MIN, "g1-m06-1", "duplicate", duplicateOf="g1-m07-1"),
    report("g1-m08", T + 5 * H, "Lone probe wording that was filed twice", "other", "friction", sug("Merge them"), agent="w8", area="undo-a"),
    report("g1-m09", T + 5 * H, "Second wording of the lone probe", "other", "friction", sug("Merge them"), agent="w9", area="undo-b"),
    triage("g1-co", T + 6 * H, "g1-m09-1", "duplicate", duplicateOf="g1-m08-1"),
    triage("g1-co", T + 7 * H, "g1-m09-1", "accepted", priority="p2"),
    report("g1-m10", T + 6 * H, "Lone probe wording kept as duplicate", "other", "friction", sug("Merge them"), agent="w10", area="undo-c"),
    triage("g1-co", T + 6 * H, "g1-m10-1", "duplicate", duplicateOf="g1-m08-1"),
], "queries": [{}, {"status": ["duplicate"]}, {"origin": "g1-m04"}]}

doc = {
    "schema": "semio.repo.blockers.scenarios/1",
    "$comment": "🧫️ Inputs of the blockers cases. Steps are applied in order, each as the origin it names; `at` is the event time. The expected outcomes are computed by 🔮️oracles/🐍️.py; regenerate them there, never edit by hand.",
    "fingerprints": [
        {"category": "build", "area": "Cargo Target-Store", "summary": "Cargo CHECK fails, because target store lock held!"},
        {"category": "build", "area": "cargo target store", "summary": "The target store lock is held, so cargo check fails"},
        {"category": "test", "area": "", "summary": "Flaky: the events store test fails on äpfel and 12 cases"},
        {"category": "other", "area": "  ", "summary": "It is a to be or not to be"},
    ],
    "similarity": [
        ["Cargo check fails because the target store lock is held", "The target store lock is held, so cargo check fails"],
        ["Disk full on build host", "Replica lag after large checkout"],
        ["alpha beta gamma delta", "alpha beta epsilon zeta"],
        ["alpha beta gamma", "alpha beta delta"],
        ["", ""],
    ],
    "scenarios": [dedupe, ranking, lifecycle, replay, rollup],
    "schemaCases": [
        {"def": "ReportPayload", "valid": True, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "bogus", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ConfirmPayload", "valid": True, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a-1"}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": "2", "origin": "g1-b", "agent": "w", "blocker": "g1-a-1"}},
        {"def": "TriagePayload", "valid": True, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "accepted", "priority": "p0"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "accepted", "priority": "p9"}},
        {"def": "ResolvePayload", "valid": True, "value": {"at": 4, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "resolution": "done"}},
        {"def": "ResolvePayload", "valid": False, "value": {"at": 4, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1"}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64, "unexpected": True}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local", "extra": 1}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "detail": None, "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "xyz"}},
        {"def": "ReportPayload", "valid": False, "value": {"at": -1, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ReportPayload", "valid": False, "value": {"at": 1, "origin": "G1-A", "agent": "w", "blocker": "g1-a-1", "summary": "s", "category": "build", "severity": "blocking", "suggestion": {"summary": "x", "kind": "fix", "scope": "local"}, "evidence": [], "fingerprint": "0" * 64}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "G1-A-1"}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a-0"}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a"}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "", "blocker": "g1-a-1"}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a-1", "client": ""}},
        {"def": "ConfirmPayload", "valid": False, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a-1", "surprise": "x"}},
        {"def": "ConfirmPayload", "valid": True, "value": {"at": 2, "origin": "g1-b", "agent": "w", "blocker": "g1-a-1", "client": "claude-code", "llm": "sonnet", "note": "again", "ticket": "26/12/17/X"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "accepted"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "duplicate"}},
        {"def": "TriagePayload", "valid": True, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "duplicate", "duplicateOf": "g1-b-2"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "duplicate", "duplicateOf": "nope"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "rejected", "duplicateOf": "g1-b-2"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "accepted", "priority": "p1", "duplicateOf": "g1-b-2"}},
        {"def": "TriagePayload", "valid": True, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "deferred", "note": "later"}},
        {"def": "TriagePayload", "valid": False, "value": {"at": 3, "origin": "g1-c", "agent": "c", "blocker": "g1-a-1", "decision": "deferred", "surprise": True}},
        {"def": "ResolvePayload", "valid": False, "value": {"at": 4, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "resolution": ""}},
        {"def": "ResolvePayload", "valid": False, "value": {"at": 4, "origin": "g1-a", "agent": "w", "blocker": "g1-a-01", "resolution": "done"}},
        {"def": "ResolvePayload", "valid": False, "value": {"at": 4, "origin": "g1-a", "agent": "w", "blocker": "g1-a-1", "resolution": "done", "unknown": 1}},
    ],
}
M.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
