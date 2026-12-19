#!/usr/bin/env python3
"""🔮️ Independent Python model of the blockers module: fingerprint and token similarity, the event-sourced fold,
scoring and ranking, restated without the Rust sources, plus `jsonschema` (draft 2020-12) judging every payload,
record, projection row and schema case against 🧬️schema/🔣️.json. Writes (with --write) or verifies the default
🧪️tests/🧫️fixtures/🔬️expected.json of the module. Run it with the repository's pinned Python (jsonschema pinned in
requirements.txt, checked at start); `repo ./📜️script.ts test` of the Rust package does."""
import hashlib
import json
import math
import re
import sys
from pathlib import Path

from importlib.metadata import version

from jsonschema import Draft202012Validator

MODULE = Path(__file__).resolve().parents[1]
PINNED = next(line.split("==")[1].strip() for line in (Path(__file__).resolve().parent / "requirements.txt").read_text(encoding="utf8").splitlines() if line.startswith("jsonschema=="))
if version("jsonschema") != PINNED:
    sys.exit(f"jsonschema {version('jsonschema')} is installed, requirements.txt pins {PINNED} / jsonschema {version('jsonschema')} ist installiert, requirements.txt fixiert {PINNED}")
FIXTURES = MODULE / "🧪️tests/🧫️fixtures"
SCHEMA = json.loads((MODULE / "🧬️schema/🔣️.json").read_text(encoding="utf8"))
SCENARIOS = FIXTURES / "📥️scenarios.json"
TARGET = FIXTURES / "🔬️expected.json"
STOP = {"and", "are", "but", "can", "cannot", "did", "does", "for", "from", "got", "has", "have", "its", "not", "that", "the", "then", "there", "they", "this", "was", "were", "when", "which", "while", "will", "with", "after", "before", "into", "than"}
STATUSES = ["open", "accepted", "deferred", "duplicate", "rejected", "resolved"]
PRIORITIES = ["p0", "p1", "p2", "p3"]
WEIGHT = {"blocking": 9, "degrading": 3, "friction": 1}
HALF_LIFE = 72 * 3600 * 1000


def tokens(text):
    found = {t for t in re.split(r"[^\w]|_", text.lower()) if len(t) >= 3 and t not in STOP}
    return sorted(found)


def normalize(text):
    return " ".join(tokens(text))


def fingerprint(category, area, summary):
    return hashlib.sha256(f"{category}\n{normalize(area)}\n{normalize(summary)}".encode("utf8")).hexdigest()


def jaccard(left, right):
    shared = len(set(left) & set(right))
    union = len(left) + len(right) - shared
    return 0.0 if union == 0 else shared / union


def clean(value):
    value = None if value is None else value.strip()
    return value or None


def score(row, now):
    scope = 1.5 if row["suggestion"]["scope"] == "fleet" else 1.0
    age = max(0, now - row["lastAt"])
    value = WEIGHT[row["severity"]] * (1 + row["confirmations"]) * max(1, len(row["origins"])) * scope * 0.5 ** (age / HALF_LIFE)
    return math.floor(value * 1e6 + 0.5) / 1e6


def canonical(rows, row):
    seen = [row["id"]]
    while row["status"] == "duplicate":
        following = rows.get(row.get("duplicateOf"))
        if following is None or following["id"] in seen:
            break
        seen.append(following["id"])
        row = following
    return row


def closes_cycle(rows, current, target):
    seen = [target]
    while True:
        if target == current:
            return True
        row = rows.get(target)
        if row is None or row["status"] != "duplicate" or "duplicateOf" not in row:
            return False
        target = row["duplicateOf"]
        if target in seen:
            return False
        seen.append(target)


def roll_up(rows):
    shares = []
    for identifier in sorted(rows):
        row = rows[identifier]
        if row["status"] != "duplicate":
            continue
        target = canonical(rows, row)
        if target["id"] != row["id"] and target["status"] != "duplicate":
            shares.append((target["id"], 1 + row["confirmations"], list(row["reporters"]), list(row["origins"]), row["lastAt"]))
    for target, occurrences, reporters, origins, last_at in shares:
        row = rows[target]
        row["confirmations"] += occurrences
        row["reporters"] += [r for r in reporters if r not in row["reporters"]]
        row["origins"] += [o for o in origins if o not in row["origins"]]
        row["lastAt"] = max(row["lastAt"], last_at)


def judge(event):
    """Why a replayed line is not applied, decided by jsonschema and the stream rules, or None."""
    origin, kind, data = event["origin"], event["kind"], event["data"]
    if kind not in PAYLOADS:
        return "unknown-kind"
    if not validator(PAYLOADS[kind]).is_valid(data):
        return "schema"
    if data["origin"] != origin:
        return "origin-mismatch"
    if kind == "blocker.report" and data["blocker"] != f"{origin}-{event['sequence']}":
        return "report-id"
    if kind == "blocker.triage" and data.get("duplicateOf") == data["blocker"]:
        return "duplicate-of-self"
    return None


def fold(events, now):
    warnings = []
    valid = []
    for event in events:
        if judge(event):
            warnings.append((event["origin"], event["sequence"]))
        else:
            valid.append(event)
    ordered = sorted(valid, key=lambda e: (e["kind"] != "blocker.report", e["data"]["at"], e["origin"], e["sequence"]))
    rows = {}
    for event in ordered:
        data, kind = event["data"], event["kind"]
        if kind == "blocker.report":
            identifier = f"{event['origin']}-{event['sequence']}"
            if identifier not in rows:
                row = {"id": identifier, "status": "open", "summary": data["summary"]}
                for key in ("detail",):
                    if key in data:
                        row[key] = data[key]
                row.update({"category": data["category"], "severity": data["severity"]})
                for key in ("area",):
                    if key in data:
                        row[key] = data[key]
                row.update({"suggestion": data["suggestion"], "evidence": data["evidence"]})
                for key in ("ticket", "goal"):
                    if key in data:
                        row[key] = data[key]
                row.update({"fingerprint": data["fingerprint"], "reporters": [data["agent"]], "origins": [data["origin"]], "confirmations": 0, "firstAt": data["at"], "lastAt": data["at"]})
                rows[identifier] = row
            continue
        row = rows.get(data["blocker"])
        if row is None:
            warnings.append((event["origin"], event["sequence"]))
            continue
        if row["status"] == "resolved":
            continue
        if kind == "blocker.confirm":
            row["confirmations"] += 1
            if data["agent"] not in row["reporters"]:
                row["reporters"].append(data["agent"])
            if data["origin"] not in row["origins"]:
                row["origins"].append(data["origin"])
            row["lastAt"] = max(row["lastAt"], data["at"])
        elif kind == "blocker.triage":
            target = data.get("duplicateOf")
            if target is not None and (target not in rows or closes_cycle(rows, data["blocker"], target)):
                warnings.append((event["origin"], event["sequence"]))
                continue
            row["status"] = data["decision"]
            row["decision"] = data["decision"]
            for key, name in (("priority", "priority"), ("duplicateOf", "duplicateOf"), ("ticket", "triageTicket")):
                row.pop(name, None)
                if key in data:
                    row[name] = data[key]
        elif kind == "blocker.resolve":
            row["status"] = "resolved"
            row["resolution"] = data["resolution"]
    roll_up(rows)
    for row in rows.values():
        row["score"] = score(row, now)
    return list(rows.values()), sorted(warnings)


def rank_key(row):
    priority = PRIORITIES.index(row["priority"]) if "priority" in row else 99
    return (STATUSES.index(row["status"]), priority, -row["score"], row["id"])


def rank(rows):
    return sorted(rows, key=rank_key)


def unresolved(row):
    return row["status"] not in ("resolved", "duplicate")


def similar(rows, summary, skip, limit=5):
    wanted = tokens(summary)
    found = [(jaccard(wanted, tokens(r["summary"])), r) for r in rows if unresolved(r) and r["id"] != skip]
    found = [(s, r) for s, r in found if s >= 0.5]
    found.sort(key=lambda pair: (-pair[0],) + rank_key(pair[1]))
    return [r for _, r in found[:limit]]


class Fleet:
    def __init__(self):
        self.logs = {}

    def events(self):
        return [dict(e, origin=o) for o, log in self.logs.items() for e in log]

    def rows(self, now):
        return rank(fold(self.events(), now)[0])

    def warnings(self, now):
        return [{"origin": origin, "sequence": sequence} for origin, sequence in fold(self.events(), now)[1]]

    def append(self, origin, kind, data):
        log = self.logs.setdefault(origin, [])
        log.append({"sequence": len(log) + 1, "kind": kind, "data": data})
        return len(log)

    def stamp(self, step):
        stamp = {"at": step["at"], "origin": step["origin"], "agent": step["agent"].strip()}
        for key in ("client", "llm"):
            if clean(step.get(key)):
                stamp[key] = clean(step.get(key))
        return stamp

    def find(self, rows, identifier):
        for row in rows:
            if row["id"] == identifier:
                return row
        raise Refusal("not-found")

    def run(self, step):
        origin = step["origin"]
        operation = step["op"]
        if operation == "append":
            return {"ok": True, "sequence": self.append(origin, step["kind"], step["data"])}
        at = step["at"]
        if operation == "report":
            return self.report(step, origin, at)
        if not step["agent"].strip():
            raise Refusal("required")
        rows = self.rows(at)
        current = self.find(rows, step["blocker"])
        if current["status"] == "resolved":
            raise Refusal("already-resolved")
        lookup = {r["id"]: r for r in rows}
        answered = step["blocker"]
        if operation == "confirm":
            current = canonical(lookup, current)
            if current["status"] == "resolved":
                raise Refusal("already-resolved")
            self.confirm(step, current["id"])
            answered = current["id"]
        elif operation == "triage":
            duplicate = clean(step.get("duplicateOf"))
            decision = step["decision"]
            if decision == "duplicate":
                if duplicate is None:
                    raise Refusal("required")
                if duplicate not in lookup or closes_cycle(lookup, current["id"], duplicate):
                    raise Refusal("invalid-duplicate")
            elif duplicate is not None:
                raise Refusal("invalid-duplicate")
            if decision == "accepted" and "priority" not in step:
                raise Refusal("required")
            data = dict(self.stamp(step), blocker=step["blocker"], decision=decision)
            for key in ("priority",):
                if key in step:
                    data[key] = step[key]
            if duplicate:
                data["duplicateOf"] = duplicate
            for key in ("ticket", "note"):
                if clean(step.get(key)):
                    data[key] = clean(step[key])
            self.append(origin, "blocker.triage", data)
        elif operation == "resolve":
            resolution = clean(step.get("resolution"))
            if not resolution:
                raise Refusal("required")
            data = dict(self.stamp(step), blocker=step["blocker"], resolution=resolution)
            if clean(step.get("ticket")):
                data["ticket"] = clean(step["ticket"])
            self.append(origin, "blocker.resolve", data)
        return {"ok": True, "blocker": self.find(self.rows(at), answered)}

    def confirm(self, step, identifier):
        data = dict(self.stamp(step), blocker=identifier)
        for key in ("note", "ticket"):
            if clean(step.get(key)):
                data[key] = clean(step[key])
        self.append(step["origin"], "blocker.confirm", data)

    def report(self, step, origin, at):
        summary = clean(step["summary"])
        if not summary:
            raise Refusal("required")
        if not step["agent"].strip():
            raise Refusal("required")
        if not clean(step["suggestion"]["summary"]):
            raise Refusal("required")
        area = clean(step.get("area"))
        print_ = fingerprint(step["category"], area or "", summary)
        before = self.rows(at)
        lookup = {r["id"]: r for r in before}
        matches = (canonical(lookup, r) for r in before if r["fingerprint"] == print_ and r["status"] != "resolved")
        existing = next((r for r in matches if r["status"] != "resolved"), None)
        if existing:
            confirm = {"origin": origin, "at": at, "agent": step["agent"], "client": step.get("client"), "llm": step.get("llm"), "note": step.get("detail"), "ticket": step.get("ticket")}
            self.confirm(confirm, existing["id"])
            blocker = self.find(self.rows(at), existing["id"])
            return {"ok": True, "confirmedExisting": True, "blocker": blocker, "similar": [r["id"] for r in similar(before, summary, existing["id"])]}
        sequence = len(self.logs.get(origin, [])) + 1
        data = dict(self.stamp(step), blocker=f"{origin}-{sequence}", summary=summary)
        if clean(step.get("detail")):
            data["detail"] = clean(step["detail"])
        data.update(category=step["category"], severity=step["severity"])
        if area:
            data["area"] = area
        data["suggestion"] = dict(step["suggestion"], summary=step["suggestion"]["summary"].strip())
        data["evidence"] = [e.strip() for e in step.get("evidence", []) if e.strip()]
        for key in ("ticket", "goal"):
            if clean(step.get(key)):
                data[key] = clean(step[key])
        data["fingerprint"] = print_
        self.append(origin, "blocker.report", data)
        blocker = self.find(self.rows(at), f"{origin}-{sequence}")
        return {"ok": True, "confirmedExisting": False, "blocker": blocker, "similar": [r["id"] for r in similar(before, summary, None)]}


class Refusal(Exception):
    def __init__(self, key):
        super().__init__(key)
        self.key = key


def list_query(rows, query):
    kept = [r for r in rows if ("status" not in query or r["status"] in query["status"]) and ("category" not in query or r["category"] == query["category"]) and ("origin" not in query or query["origin"] in r["origins"])]
    return kept[: query.get("limit", len(kept))]


def clip(value, width):
    flat = " ".join(value.split())
    return flat if len(flat) <= width else flat[: width - 1] + "…"


def table(rows, language):
    """📊️ The table of ranked rows in exactly one language, or None when the schema's `Table` has none in it."""
    texts = SCHEMA["$defs"]["Table"]["const"]
    if language not in texts["columns"]:
        return None
    if not rows:
        return [texts["empty"][language]]

    def line(cells):
        return f"{cells[0]:>3}  {cells[1]:<16} {cells[2]:<9} {cells[3]:<4} {cells[4]:<9} {cells[5]:<13} {cells[6]:>5} {cells[7]:>4} {cells[8]:>7}  {cells[9]}"

    lines = [line(texts["columns"][language])]
    for index, row in enumerate(rows, start=1):
        lines.append(line([str(index), clip(row["id"], 16), row["status"], row.get("priority", ""), row["severity"], row["category"], f"{row['confirmations'] + 1}x", str(len(row["origins"])), f"{row['score']:.1f}", clip(row["summary"], 90)]))
        linked = next((t for t in (row.get("triageTicket"), row.get("ticket")) if t), None)
        lines.append(f"{'':>5}↳ [{row['suggestion']['scope']}/{row['suggestion']['kind']}] {clip(row['suggestion']['summary'], 100)}{'' if linked is None else f'  ({linked})'}")
    return lines


def build():
    spec = json.loads(SCENARIOS.read_text(encoding="utf8"))
    prints = []
    for item in spec["fingerprints"]:
        prints.append({"normalizedArea": normalize(item["area"]), "normalizedSummary": normalize(item["summary"]), "tokens": tokens(item["summary"]), "fingerprint": fingerprint(item["category"], clean(item["area"]) or "", item["summary"])})
    similarity = [{"jaccard": jaccard(tokens(a), tokens(b))} for a, b in spec["similarity"]]
    scenarios = []
    for scenario in spec["scenarios"]:
        fleet = Fleet()
        steps = []
        for step in scenario["steps"]:
            try:
                steps.append(fleet.run(step))
            except Refusal as refusal:
                steps.append({"ok": False, "error": refusal.key})
        rows = fleet.rows(scenario["now"])
        warnings = fleet.warnings(scenario["now"])
        queries = [{"ids": [r["id"] for r in found], "scores": [r["score"] for r in found]} for found in (list_query(rows, q) for q in scenario["queries"])]
        scenarios.append({"id": scenario["id"], "steps": steps, "queries": queries, "rows": rows, "warnings": warnings, "events": {o: log for o, log in sorted(fleet.logs.items())}})
    tables = []
    for item in spec["tables"]:
        scenario = next(entry for entry in scenarios if entry["id"] == item["scenario"])
        lines = table(list_query(scenario["rows"], item["query"]), item["language"])
        tables.append({"refused": True} if lines is None else {"lines": lines})
    return {"schema": "semio.repo.blockers.expected/1", "$comment": "🔬️ Expected answers computed by the independent Python model 🔮️oracles/🐍️.py. Regenerate with --write; never edit by hand.", "oracle": {"script": "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🔮️oracles/🐍️.py", "tool": "python3", "libraries": ["jsonschema", "hashlib", "re"]}, "fingerprints": prints, "similarity": similarity, "scenarios": scenarios, "tables": tables}


def validator(name):
    return Draft202012Validator({"$schema": "https://json-schema.org/draft/2020-12/schema", "$ref": f"#/$defs/{name}", "$defs": SCHEMA["$defs"]})


PAYLOADS = {"blocker.report": "ReportPayload", "blocker.confirm": "ConfirmPayload", "blocker.triage": "TriagePayload", "blocker.resolve": "ResolvePayload"}


def conform(expected):
    problems = []
    spec = json.loads(SCENARIOS.read_text(encoding="utf8"))
    for scenario in expected["scenarios"]:
        refused = {(w["origin"], w["sequence"]) for w in scenario["warnings"]}
        for origin, log in scenario["events"].items():
            for event in log:
                if (origin, event["sequence"]) in refused:
                    continue
                record = {"schema": "semio.event/1", "sequence": event["sequence"], "id": f"{event['kind']}:{origin}-{event['sequence']}", "kind": event["kind"], "data": event["data"], "checksum": "0" * 64}
                for error in validator("Record").iter_errors(record):
                    problems.append(f"{scenario['id']} {origin}#{event['sequence']}: {error.message}")
                if event["data"]["origin"] != origin:
                    problems.append(f"{scenario['id']} {origin}#{event['sequence']}: origin mismatch")
        for row in scenario["rows"]:
            for error in validator("Blocker").iter_errors(row):
                problems.append(f"{scenario['id']} {row['id']}: {error.message}")
        for error in validator("Listing").iter_errors({"blockers": scenario["rows"], "warnings": []}):
            problems.append(f"{scenario['id']} list: {error.message}")
    sample = {"origin": "g1-a", "sequence": 2, "kind": "blocker.report", "key": "unknown-field", "message": "replay.unknown-field: unknown member x / unbekanntes Feld x"}
    if not validator("Warning").is_valid(sample) or validator("Warning").is_valid(dict(sample, extra=1)) or validator("Warning").is_valid({k: v for k, v in sample.items() if k != "key"}):
        problems.append("warning shape")
    for entry in expected["fingerprints"]:
        if not re.fullmatch(r"[0-9a-f]{64}", entry["fingerprint"]):
            problems.append("fingerprint shape")
    for case in spec["schemaCases"]:
        valid = validator(case["def"]).is_valid(case["value"])
        if valid != case["valid"]:
            problems.append(f"schema case {case['def']}: expected valid={case['valid']}")
    return problems


def main():
    expected = build()
    problems = conform(expected)
    if problems:
        sys.exit("\n".join(problems))
    text = json.dumps(expected, ensure_ascii=False, indent=1) + "\n"
    if "--write" in sys.argv:
        TARGET.write_text(text, encoding="utf8")
    elif TARGET.read_text(encoding="utf8") != text:
        sys.exit(f"Changed fixture: {TARGET}")


if __name__ == "__main__":
    main()
