"""🌳️ Reads the daemon tree the warden publishes in the recorded samples: median megabytes and process count per kind of process, the whole tree, and idle test children among the warden subjects.

Usage: python3 -I offload-saturation-memory-tree.py <samples.jsonl>"""
import collections
import json
import re
import statistics
import sys

rows = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
rows = [row for row in rows if row.get("memory")]


def kind(command):
    if " replica run" in command:
        return "repo replica run"
    words = command.split()
    program = words[0].rsplit("/", 1)[-1] if words else "?"
    scripts = [w for w in words[1:] if re.search(r"\.(ts|js|sh|py)$", w)]
    tail = "/".join(scripts[0].split("/")[-3:]) if scripts else " ".join(words[1:4])
    return f"{program} {tail}"[:110]


sizes, counts, per_sample = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
for row in rows:
    tree = row["memory"].get("tree") or []
    here = collections.defaultdict(list)
    for process in tree:
        here[kind(process["command"])].append(process["megabytes"])
    for name, values in here.items():
        sizes[name].append(sum(values))
        counts[name].append(len(values))
    per_sample["listed tree"].append(sum(p["megabytes"] for p in tree))
    bun = [p["megabytes"] for p in tree if p["command"].split()[0].endswith("bun")]
    per_sample["bun processes in the tree"].append(len(bun))
    per_sample["bun megabytes in the tree"].append(sum(bun))
    for other in row["memory"].get("others") or []:
        if "fleet/entry/boot.sh" in other["command"]:
            per_sample["whole daemon tree megabytes"].append(other["megabytes"])
            per_sample["whole daemon tree processes"].append(other["processes"])
print(len(rows), "samples")
for name, values in per_sample.items():
    print(f"{name}: median {statistics.median(values):.0f}, max {max(values)}")
for name in sorted(sizes, key=lambda n: -statistics.median(sizes[n]) * len(sizes[n])):
    share = len(sizes[name]) / len(rows)
    if share > 0.1:
        print(f"{statistics.median(sizes[name]):6.0f} MB x{statistics.median(counts[name]):.0f} in {100 * share:3.0f} % | {name}")
subjects = [s for row in rows for s in (row["memory"].get("subjects") or {}).get("top") or []]
print("subject fields", sorted({k for s in subjects for k in s}))
for name in sorted({s.get("kind") for s in subjects}, key=str):
    values = [s["megabytes"] for s in subjects if s.get("kind") == name]
    print("subject", name, len(values), "rows, median", statistics.median(values))
print("remote-execution sidecar processes and warden, median per worker when listed")
for marker in ("sidecar/🟦️.ts health", "sidecar/🟦️.ts agent", "sidecar/🟦️.ts pool", "sidecar/🟦️.ts ready", "warden/⌨️main", "os-mcp"):
    values = [sum(p["megabytes"] for p in r["memory"]["tree"] if marker in p["command"]) for r in rows]
    listed = [v for v in values if v]
    print(f"{marker}: median {statistics.median(listed) if listed else 0:.0f} MB, listed in {100 * len(listed) / len(rows):.0f} %")
idle = {}
for origin in sorted({r["origin"] for r in rows}):
    series, history, totals = [r for r in rows if r["origin"] == origin], {}, []
    for r in series:
        total = 0
        for s in (r["memory"].get("subjects") or {}).get("top") or []:
            old = [q for at, q in history.setdefault(s["pid"], []) if r["atMs"] - at >= 300_000]
            total += s["megabytes"] if old and s["cpuSeconds"] - old[-1]["cpuSeconds"] < 1 else 0
            history[s["pid"]].append((r["atMs"], s))
        totals.append(total)
    print(origin, "subjects under 1 CPU second in 5 minutes: median", statistics.median(totals), "MB, max", max(totals))
