#!/usr/bin/env python3
"""⏱️ One slider release, segment by segment, over pill recordings. `speed-timeline.py <name>...` (names like cf4-1)."""
import json, re, sys, statistics, collections
from pathlib import Path

HERE = Path(__file__).resolve().parent / "🗑️generated"


def load(name, part):
    return [json.loads(line) for line in open(HERE / f"pill-{name}.{part}jsonl") if line.strip()]


def union(spans):
    total, end = 0, None
    for a, b in sorted(spans):
        if end is None or a > end:
            total += b - a
            end = b
        elif b > end:
            total += b - end
            end = b
    return total


def run(name):
    head = load(name, "")[0]
    d, drawn = head["draggedAt"], head.get("drawnAfter")
    rows = [r for r in load(name, "rows.") if not r.get("collapsed")]
    guest = next(r["worker"] for r in rows if str(r.get("actor", "")).startswith("procedural"))
    mine = [r for r in rows if r.get("worker") == guest and r["t"] >= d - 50]
    release = next((r["t"] for r in mine if any(e["kind"] == "surface-visible" for e in r.get("events", []))), d)
    release = d
    asked, spans = {}, []
    for r in mine:
        if r.get("kind") == "turn" and r["direction"] == "out":
            asked[r.get("requestId")] = r["t"]
        elif r["direction"] == "in" and r.get("requestId") in asked:
            spans.append((asked.pop(r["requestId"]), r["t"]))
    invokes, completed, emits, sent, commands = [], {}, collections.defaultdict(list), collections.defaultdict(list), collections.Counter()
    for r in mine:
        for x in r.get("effects", []):
            if x["tag"] == "invoke-extension" and x.get("capability") in ("evaluate", "readScene"):
                invokes.append((r["t"], str(x.get("req"))))
            if x.get("action") == "flowEvalTick":
                emits[x["window"][13:]].append(r["t"])
        for e in r.get("events", []):
            if e["kind"] == "completed":
                completed[str(e.get("req"))] = r["t"]
        c = r.get("command")
        if c and c.get("action"):
            commands[c["action"]] += 1
            if c["action"] == "flowEvalTick":
                sent[c["window"][13:]].append(r["t"])
    calls, pending = [], {}
    for m in load(name, "draw."):
        if m["t"] < d:
            continue
        for p in m.get("payloads", []):
            if m["direction"] == "out" and m.get("capability") in ("evaluate", "readScene"):
                o = json.loads(p["text"]) if p.get("text", "").startswith("{") else {}
                call = dict(out=m["t"], cap=m["capability"], node=o.get("neuronId"), resume=bool(o.get("resume")), reply=None, size=None)
                pending[m["requestId"]] = call
                calls.append(call)
            elif m["direction"] == "in" and m.get("requestId") in pending:
                call = pending.pop(m["requestId"])
                call["reply"], call["size"] = m["t"], p.get("length")
    for call, (t, req) in zip(calls, invokes):
        call["invoke"], call["done"] = t, completed.get(req)
    commit = None
    for m in load(name, "messages."):
        if m["t"] >= d and "generationBefore" in m.get("body", ""):
            commit = m["t"]
            break
    total = drawn * 1000 if drawn else None
    claims = sum(1 for r in mine for x in r.get("effects", []) if x.get("capability") == "extension.claims" and (total is None or r["t"] <= d + total))
    kinds, opened = collections.defaultdict(lambda: [0, 0]), {}
    for r in mine:
        if r.get("kind") == "turn" and r["direction"] == "out":
            opened[r.get("requestId")] = r
        elif r["direction"] == "in" and r.get("requestId") in opened:
            q = opened.pop(r["requestId"])
            if total is not None and not d <= q["t"] <= d + total:
                continue
            events, command = [e["kind"] for e in q.get("events", [])], q.get("command")
            label = ("command " + str(command.get("action") or "page without action")) if command else ("event " + events[0]) if events else "empty poll"
            kinds[label][0] += 1
            kinds[label][1] += r["t"] - q["t"]
    return dict(claims=claims, kinds=dict(kinds), name=name, d=d, total=total, commit=commit, calls=calls, emits=emits, sent=sent, spans=spans, commands=commands)


def seg(r):
    d, calls = r["d"], [c for c in r["calls"] if c.get("done") and c.get("reply") and "invoke" in c]
    evals = [c for c in calls if c["cap"] == "evaluate"]
    scenes = [c for c in calls if c["cap"] == "readScene"]
    preview_emits, preview_sent = sorted(r["emits"]["preview"]), sorted(r["sent"]["preview"])
    after = []
    for c in evals:
        nxt = next((t for t, _ in [(i["invoke"], i) for i in calls] if t > c["done"]), None)
        tick = next((t for t in preview_emits if t >= c["done"]), None)
        if tick is not None and nxt is not None and nxt >= tick:
            sent = next((t for t in preview_sent if t >= tick), None)
            if sent is not None:
                after.append((tick - c["done"], sent - tick, nxt - sent))
    end = max([c["done"] for c in calls] or [d])
    med = lambda values: statistics.median(values) if values else None
    pixel = d + r["total"] if r["total"] else None
    busy = union([(max(a, d), min(b, pixel or b)) for a, b in r["spans"] if b > d and (pixel is None or a < pixel)])
    draw_busy = union([(c["out"], c["reply"]) for c in calls if pixel is None or c["out"] < pixel])
    fresh = collections.Counter(c["node"] for c in evals if not c["resume"])
    resumes = collections.Counter(c["node"] for c in evals if c["resume"])
    node_end = {}
    for c in evals:
        node_end.setdefault(c["node"], []).append(c)
    return {
        "total s": r["total"] and r["total"] / 1000,
        "release->commit": r["commit"] and (r["commit"] - d) / 1000,
        "release->first tick sent": preview_sent and (preview_sent[0] - d) / 1000,
        "release->first draw call": evals and (evals[0]["out"] - d) / 1000,
        "first draw call->rect done": (lambda l: l and (max(c["done"] for c in l) - l[0]["out"]) / 1000)(node_end.get("rect", [])),
        "rect done->outline done": (lambda a, b: a and b and (max(c["done"] for c in b) - max(c["done"] for c in a)) / 1000)(node_end.get("rect", []), node_end.get("outline", [])),
        "last extension answer->pixels": pixel and (pixel - end) / 1000,
        "readScene first call->last answer": scenes and (max(c["done"] for c in scenes) - scenes[0]["out"]) / 1000,
        "per call: queue before draw (ms)": med([c["out"] - c["invoke"] for c in calls]),
        "per call: draw computes (ms)": med([c["reply"] - c["out"] for c in calls]),
        "per call: answer back to guest (ms)": med([c["done"] - c["reply"] for c in calls]),
        "per round: delivery->next tick asked (ms)": med([a[0] for a in after]),
        "per round: tick asked->sent (ms)": med([a[1] for a in after]),
        "per round: tick sent->next call (ms)": med([a[2] for a in after]),
        "evaluate calls": len(evals),
        "fresh calls rect": fresh.get("rect", 0),
        "fresh calls outline": fresh.get("outline", 0),
        "resume rounds rect": resumes.get("rect", 0),
        "resume rounds outline": resumes.get("outline", 0),
        "readScene calls": len(scenes),
        "preview ticks sent": len([t for t in preview_sent if pixel is None or t <= pixel]),
        "generate-preview ticks sent": len([t for t in r["sent"]["generate-preview"] if pixel is None or t <= pixel]),
        "guest turn time, union (s)": busy / 1000,
        "draw call time, union (s)": draw_busy / 1000,
        "guest turns": sum(v[0] for v in r["kinds"].values()),
        "extension.claims notifications": r["claims"],
        "neither busy (s)": r["total"] and (r["total"] - busy - draw_busy) / 1000,
    }


names = sys.argv[1:]
rows = [seg(run(n)) for n in names]
print("| measure | median | min | max |\n|---|---|---|---|")
for key in rows[0]:
    values = [row[key] for row in rows if isinstance(row[key], (int, float))]
    if values:
        fmt = (lambda v: f"{v:.2f}") if any(isinstance(v, float) and v < 60 for v in values) else (lambda v: f"{v:.0f}")
        print(f"| {key} | {fmt(statistics.median(values))} | {fmt(min(values))} | {fmt(max(values))} |")

labels = sorted({k for n in names for k in run(n)["kinds"]})
data = [run(n)["kinds"] for n in names]
print("\n| turn carried | turns (median) | seconds (median) |\n|---|---|---|")
for label in sorted(labels, key=lambda k: -statistics.median(x.get(k, [0, 0])[1] for x in data)):
    print(f"| {label} | {statistics.median(x.get(label, [0, 0])[0] for x in data):.0f} | {statistics.median(x.get(label, [0, 0])[1] for x in data) / 1000:.2f} |")
