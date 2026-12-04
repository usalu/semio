#!/usr/bin/env python3
"""🐍️ Independent model of the edit to preview cycle (standard library only): `<schema> <corpus>` reduces every profile of the corpus to time per phase and builds the attribution table of every run series, printed as JSON."""
import json, math, statistics, sys

schema = json.load(open(sys.argv[1], encoding="utf-8"))["definitions"]
corpus = json.load(open(sys.argv[2], encoding="utf-8"))
phases = schema["Phases"]["const"]
ids = [p["id"] for p in phases]
tenth = lambda x: math.floor(x * 10 + 0.5) / 10


def phase_of(name):
    for phase in phases:
        if any(name.startswith(prefix) for prefix in phase["prefixes"]):
            return phase["id"]
    return "other"


def observe(documents, wall):
    totals = {i: 0.0 for i in ids}
    anchor = min((doc["timeOrigin"] for doc in documents), default=0)
    spans, seen = [], set()
    for document in documents:
        for row in document["rows"]:
            fingerprint = (document["pid"], document["timeOrigin"], row["id"])
            if fingerprint in seen:
                continue
            seen.add(fingerprint)
            start = document["timeOrigin"] - anchor + row["start"]
            end = min(wall, start + row["duration"])
            if end > max(start, 0):
                priority = (document["timeOrigin"], document["pid"], row["depth"], row["id"])
                spans.append((max(0, start), end, priority, phase_of(row["phase"])))
    cuts = sorted({point for span in spans for point in span[:2]})
    for start, end in zip(cuts, cuts[1:]):
        active = [span for span in spans if span[0] <= start and end <= span[1]]
        if active:
            totals[max(active, key=lambda span: span[2])[3]] += end - start
    totals["uncovered"] = max(0.0, wall - sum(v for k, v in totals.items() if k != "uncovered"))
    return {"wallMs": tenth(wall), "processes": len({d["pid"] for d in documents}), "phases": {i: tenth(totals[i]) for i in ids}}


def summary(samples):
    good = [s for s in samples if s["exit"] == 0]
    if not good:
        return {"runs": len(samples), "failed": len(samples), "medianWallMs": None, "slowestWallMs": None, "rows": []}
    wall = statistics.median(s["wallMs"] for s in good)
    slowest = max(good, key=lambda s: s["wallMs"])
    rows = []
    for i in ids:
        median = statistics.median(s["phases"][i] for s in good)
        rows.append({"phase": i, "medianMs": tenth(median), "slowestMs": tenth(slowest["phases"][i]), "share": math.floor(median / wall * 1000 + 0.5) / 1000 if wall else 0})
    return {"runs": len(samples), "failed": len(samples) - len(good), "medianWallMs": tenth(wall), "slowestWallMs": tenth(slowest["wallMs"]), "rows": rows}


print(json.dumps({"observe": [observe(c["documents"], c["wall"]) for c in corpus["observe"]], "summary": [summary(c["samples"]) for c in corpus["summary"]]}))
