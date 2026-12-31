#!/usr/bin/env python3
"""🐍️ Independent oracle of the old-tools findings of the fleet hosts view. It shares no code with `../🟦️.ts`: it reads only the schemas (policy, finding, texts, record) and the cases and re-derives the findings and their lines.

usage: 📅️old-tools.py            run the oracle against the cases
"""
import datetime
import json
import re
import unicodedata
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
read = lambda path: json.loads(path.read_text(encoding="utf-8"))
schema = read(here.parent / "🧬️schema" / "🔣️.json")
readiness = read(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "🚦️ready" / "🧬️schema" / "🔣️.json")["definitions"]
promoted = read(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "🚦️ready" / "🍽️serving" / "📅️promoted" / "🧬️schema" / "🔣️.json")["definitions"]["Promoted"]
failure = read(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "🚦️ready" / "🧬️schema" / "🔣️.json")["definitions"]["PromotionFailure"]
waiting = read(here.parents[6].parents[0] / "🔨️modules" / "🏃️process" / "🏗️build" / "🌡️host-capacity" / "⏳️published-waiters" / "🔣️.json")["Record"]
cases = read(here / "🧫️old-tools.json")
definitions = schema["definitions"]
messages = definitions["Messages"]["const"]


def minute(milliseconds):
    return datetime.datetime.fromtimestamp(milliseconds // 1000, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%MZ")


def one_line(text):
    limit = definitions["Policy"]["const"]["oldTools"]["refusal"]["maximumCharacters"]
    text = re.sub("\x1b\\[[0-9;?]*[ -/]*[@-~]", "", text)
    kept = "".join(" " if one != "\u200d" and (unicodedata.category(one) in ("Cc", "Cf", "Cs") or unicodedata.category(one)[0] == "Z") else one for one in text)
    kept = " ".join(part for part in kept.split(" ") if part)
    return kept[: limit - 1] + "\u2026" if len(kept) > limit else kept


def refusal(record, origin, not_before):
    rules = definitions["Policy"]["const"]["oldTools"]["refusal"]
    if record is None:
        return None, True
    if not Draft7Validator(failure).is_valid(record) or record["origin"] != origin:
        return None, False
    if record["updatedMs"] < not_before:
        return None, True
    lines = [line for line in map(one_line, record["lines"]) if line]
    told = [line for line in lines if re.search(rules["sentence"], line)] or [line for line in lines if not re.search(rules["skipped"], line)]
    return (told[-1] if told else None), False


def renewal(record, origin, at):
    rules = definitions["Policy"]["const"]
    if not Draft7Validator(waiting).is_valid(record) or record["origin"] != origin:
        return None, False
    if at - record["atMs"] > rules["freshness"]["liveSeconds"] * 1000:
        return None, False
    priorities = [row["priority"] for row in record["longest"]]
    seconds = [row["waitingSeconds"] for row in record["longest"] if row["priority"] == rules["oldTools"]["waiting"]["priority"]]
    since = record["atMs"] - max(seconds) * 1000 if seconds else 0
    absent = record["count"] <= len(priorities) and not seconds and rules["oldTools"]["waiting"]["unattendedPriority"] not in priorities
    return (since if since > 0 else None), absent


def why(origin, record, at, refusals, waiters):
    told, unrefused = refusal(refusals.get(origin), origin, max(record["behindSinceMs"], record["promotedAtMs"]))
    if told is not None:
        return {"why": {"kind": "refused", "refusal": told}}
    since, absent = renewal(waiters.get(origin), origin, at)
    if since is not None:
        return {"why": {"kind": "waiting", "since": minute(since)}}
    return {"why": {"kind": "idle"}} if absent and unrefused else {}


def findings(records, at, refusals, waiters):
    result = []
    for origin, record in records.items():
        if not isinstance(record, dict) or not Draft7Validator(promoted).is_valid(record) or record["origin"] != origin:
            continue
        since = record["behindSinceMs"]
        if at - record["updatedMs"] >= readiness["ServingPolicy"]["const"]["freshMilliseconds"] or since is None:
            continue
        if at - since <= definitions["Policy"]["const"]["oldTools"]["behindMinutesAbove"] * 60000:
            continue
        hub = origin.endswith(readiness["Policy"]["const"]["serverSuffix"])
        result.append({"id": "old-tools", "severity": "alert" if hub else "warn", "origin": origin, "promotedAt": minute(record["promotedAtMs"]), "ageSeconds": (at - since) // 1000, **why(origin, record, at, refusals, waiters)})
    return sorted(result, key=lambda row: (row["severity"], row["origin"]))


def line(row, language):
    text = messages["finding." + row["id"]][language]
    for name, value in (("origin", row["origin"]), ("promotedAt", row["promotedAt"]), ("minutes", row["ageSeconds"] // 60)):
        text = text.replace("{" + name + "}", str(value))
    reason = row.get("why", {"kind": "unrecorded"})
    tail = messages["finding.old-tools." + reason["kind"]][language]
    for name in ("refusal", "since"):
        if name in reason:
            tail = tail.replace("{" + name + "}", reason[name])
    return messages["severity." + row["severity"]][language] + ": " + text + " " + tail


class OldTools(unittest.TestCase):
    def test_cases(self):
        for case in cases["cases"]:
            with self.subTest(case["name"]):
                rows = findings(case["promoted"], cases["atMs"], case.get("refusals", {}), case.get("waiters", {}))
                self.assertEqual(rows, case["expected"])
                for row in rows:
                    Draft7Validator(definitions["Finding"]).validate(row)
                for language in ("en", "de"):
                    self.assertEqual([line(row, language) for row in rows], case["lines"][language])


if __name__ == "__main__":
    unittest.main()
