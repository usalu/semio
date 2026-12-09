#!/usr/bin/env python3
"""🏷️ Independent oracle of the declared file claims. It shares no code with `../🟦️.ts`: it reads the policy of `../🧬️schema/🔣️.json`, folds every scenario of the language-agnostic fixture (events in time order, first claimer of overlapping paths wins, stale claims drop out), normalises paths, validates agent names and builds output folders with the standard library only.

usage: python3 -I 🐍️.py            check the fixture, exit 0 when every vector agrees, 1 on any mismatch
       python3 -I 🐍️.py --emit     print the fixture the scenarios below imply
Python 3.9 compatible."""
import json, os, re, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
P = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]
FIXTURE_PATH = os.path.join(HERE, "🧫️fixtures", "🔣️.json")
T0 = 1000000000000
HOUR = 3600000
TTL = P["timeToLiveMilliseconds"]


def ev(id_, kind, agent, path, at, ticket=None, note=None):
    row = {"version": 1, "id": id_, "kind": kind, "agent": agent, "path": path, "atMs": at}
    if ticket is not None:
        row["ticket"] = ticket
    if note is not None:
        row["note"] = note
    return row


SCENARIOS = [
    ("first claim wins, the second is a conflict", [ev("00000001", "claimed", "a", "src/a.ts", T0), ev("00000002", "claimed", "b", "src/a.ts", T0 + 1)], T0 + 10, [("b", "src/a.ts"), ("a", "src/a.ts"), ("c", "src/b.ts")]),
    ("a directory claim covers the files below it", [ev("00000001", "claimed", "a", "src/", T0), ev("00000002", "claimed", "b", "src/x/y.ts", T0 + 5)], T0 + 10, [("b", "src/"), ("b", "other/z.ts"), ("b", "srcs/z.ts")]),
    ("a file claim blocks the directory above it", [ev("00000001", "claimed", "a", "src/x/y.ts", T0), ev("00000002", "claimed", "b", "src/", T0 + 5)], T0 + 10, [("b", "src/"), ("a", "src/")]),
    ("a release frees the path", [ev("00000001", "claimed", "a", "f.ts", T0), ev("00000002", "released", "a", "f.ts", T0 + 1), ev("00000003", "claimed", "b", "f.ts", T0 + 2)], T0 + 10, [("a", "f.ts"), ("b", "f.ts")]),
    ("fixed frees the path like a release", [ev("00000001", "claimed", "a", "f.ts", T0, "26/11/29/X", "fix the parser"), ev("00000002", "fixed", "a", "f.ts", T0 + 1)], T0 + 10, [("b", "f.ts")]),
    ("a release by a stranger changes nothing", [ev("00000001", "claimed", "a", "f.ts", T0), ev("00000002", "released", "b", "f.ts", T0 + 1)], T0 + 10, [("b", "f.ts")]),
    ("a claim is stale after the time to live", [ev("00000001", "claimed", "a", "f.ts", T0), ev("00000002", "claimed", "b", "f.ts", T0 + TTL)], T0 + TTL + 5, [("a", "f.ts"), ("c", "f.ts")]),
    ("a refresh extends the claim and keeps its start", [ev("00000001", "claimed", "a", "f.ts", T0), ev("00000002", "claimed", "a", "f.ts", T0 + 3 * HOUR // 2), ev("00000003", "claimed", "b", "f.ts", T0 + 5 * HOUR // 2)], T0 + 3 * HOUR, [("b", "f.ts"), ("a", "f.ts")]),
    ("the id orders events of the same millisecond", [ev("00000002", "claimed", "a", "f.ts", T0), ev("00000001", "claimed", "b", "f.ts", T0)], T0 + 1, [("a", "f.ts"), ("b", "f.ts")]),
    ("nothing is active after the time to live, the fold keeps no stale claim", [ev("00000001", "claimed", "a", "f.ts", T0), ev("00000002", "claimed", "b", "g.ts", T0 + HOUR)], T0 + 3 * HOUR, [("c", "f.ts"), ("c", "g.ts")]),
]
PATHS = ["src/a.ts", "./src/a.ts", "src\\a.ts", "src//a.ts", "src/", "/etc/passwd", "C:\\x", "a/../b", "..", "", "a/./b", "e\u0301.txt", "x" * 241, "a\u0000b", "./", ".", "🧰️framework/📁️filesystem/", "a/b/.."]
AGENTS = ["a\n", "H273", "claude-code.1", "agent_1", "", "-x", "a b", "a/b", "..", "x" * 41, "x" * 40]
OUTPUT_TICKETS = [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION", "t/" + "x" * 240]


def normalize(text):
    s = unicodedata.normalize("NFC", text)
    if "\0" in s:
        return None
    s = s.replace("\\", "/")
    if s.startswith("/") or re.match(r"^[A-Za-z]:", s):
        return None
    parts = [part for part in s.split("/") if part not in ("", ".")]
    if ".." in parts or not parts:
        return None
    out = "/".join(parts) + ("/" if s.endswith("/") else "")
    return out if len(out) <= P["maximumPathLength"] else None


def overlap(a, b):
    return a == b or (a.endswith("/") and b.startswith(a)) or (b.endswith("/") and a.startswith(b))


def active(claim, at):
    return at - claim["atMs"] < TTL


def holder_of(claims, agent, path, at):
    others = [c for c in claims if c["agent"] != agent and active(c, at) and overlap(c["path"], path)]
    return min(others, key=lambda c: (c["sinceMs"], c["path"], c["agent"])) if others else None


def fold(events):
    claims, conflicts = [], []
    for e in sorted(events, key=lambda x: (x["atMs"], x["id"])):
        claims = [c for c in claims if active(c, e["atMs"])]
        if e["kind"] == "claimed":
            held = holder_of(claims, e["agent"], e["path"], e["atMs"])
            if held is not None:
                conflicts.append({"path": e["path"], "agent": e["agent"], "atMs": e["atMs"], "heldBy": held["agent"], "heldPath": held["path"]})
                continue
            own = next((c for c in claims if c["agent"] == e["agent"] and c["path"] == e["path"]), None)
            if own is not None:
                own["atMs"] = e["atMs"]
            else:
                claims.append({"path": e["path"], "agent": e["agent"], "sinceMs": e["atMs"], "atMs": e["atMs"]})
        else:
            claims = [c for c in claims if not (c["agent"] == e["agent"] and c["path"] == e["path"])]
    return claims, conflicts


def scenario(spec):
    name, events, now, queries = spec
    claims, conflicts = fold(events)
    live = sorted([c for c in claims if active(c, now)], key=lambda c: (c["path"], c["agent"]))
    answers = []
    for agent, path in queries:
        held = holder_of(live, agent, path, now)
        if held is not None:
            answers.append({"agent": agent, "path": path, "granted": False, "reason": "held", "holder": held["agent"], "heldPath": held["path"]})
        else:
            mine = any(c["agent"] == agent and c["path"] == path for c in live)
            answers.append({"agent": agent, "path": path, "granted": True, "reason": "refreshed" if mine else "granted"})
    return {"name": name, "events": events, "nowMs": now, "claims": live, "conflicts": conflicts, "queries": answers}


def agent_valid(agent):
    return re.fullmatch(P["agentPattern"], agent) is not None


def output_path(ticket, agent):
    if not agent_valid(agent):
        return None
    out = ticket + "/" + P["outputDirectoryName"] + "/" + agent
    return out if len(unicodedata.normalize("NFC", out)) <= P["maximumOutputPathLength"] else None


def read_case(name, now, files, damaged):
    rows = [{"name": "%013d-a-%s.json" % (at, i), "event": ev(i, "claimed", "a", "src/a.ts", at)} for i, at in files]
    rows += [{"name": "%013d-a-%s.json" % (at, i), "raw": "{"} for i, at in damaged]
    kept = sorted([(at, i) for i, at in files if at >= now - P["retentionMilliseconds"]], reverse=True)
    return {"name": name, "nowMs": now, "files": rows, "events": [i for _, i in kept]}


READS = [read_case("events older than the retention are skipped and damaged files ignored", 2000000000000,
                   [("00000001", 2000000000000 - P["retentionMilliseconds"] - 1), ("00000002", 2000000000000 - P["retentionMilliseconds"]), ("00000003", 2000000000000 - 10)],
                   [("0000000f", 2000000000000 - 5)])]


def product():
    return {"version": 1, "paths": [{"input": p, "path": normalize(p)} for p in PATHS], "agents": [{"agent": a, "valid": agent_valid(a)} for a in AGENTS],
            "outputs": [{"ticket": t, "agent": a, "path": output_path(t, a)} for t in OUTPUT_TICKETS for a in ["H273", "bad agent"]],
            "scenarios": [scenario(s) for s in SCENARIOS], "reads": READS}


def main():
    if "--emit" in sys.argv:
        print(json.dumps(product(), ensure_ascii=False, indent=1))
        return 0
    fixture = json.load(open(FIXTURE_PATH, encoding="utf8"))
    expected = product()
    mismatches = 0
    for key in ("paths", "agents", "outputs", "reads"):
        if fixture[key] != expected[key]:
            mismatches += 1
            print("MISMATCH", key)
    for row, want in zip(fixture["scenarios"], expected["scenarios"]):
        if row != want:
            mismatches += 1
            print("MISMATCH scenario", row["name"])
    if len(fixture["scenarios"]) != len(expected["scenarios"]):
        mismatches += 1
    print("%d scenarios, %d paths, %d mismatches" % (len(fixture["scenarios"]), len(fixture["paths"]), mismatches))
    return 1 if mismatches else 0


sys.exit(main())
