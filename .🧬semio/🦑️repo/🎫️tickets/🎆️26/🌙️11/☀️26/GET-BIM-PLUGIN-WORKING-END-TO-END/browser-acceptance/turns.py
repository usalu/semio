"""⏱️ Splits a browser trace into guest turns and named function trees. usage: python3 -I turns.py <trace.json> <names.json> [depth] [min share %]"""
import json, re, sys
from collections import Counter, defaultdict
trace, names = json.load(open(sys.argv[1]))["traceEvents"], json.load(open(sys.argv[2]))
depth, floor = int((sys.argv + [0] * 5)[3] or 14), float((sys.argv + [0] * 5)[4] or 3)
marks = [e for e in trace if "blink.user_timing" in e.get("cat", "") and e["name"] == "semio.hop.worker.guest"]
starts = {}; spans = []
for e in sorted(marks, key=lambda e: e["ts"]):
    if e["ph"] in "bB": starts[e.get("id", e.get("id2", {}) and str(e.get("id2")))] = e["ts"]
    elif e["ph"] in "eE":
        s = starts.pop(e.get("id", e.get("id2", {}) and str(e.get("id2"))), None)
        if s is not None: spans.append((s, e["ts"]))
print("guest turns", len(spans), "ms", round(sum(b - a for a, b in spans) / 1000), "| of 8 ms or more:", " ".join(f"{(a - spans[0][0]) / 1000:.0f}+{(b - a) / 1000:.0f}" for a, b in spans if b - a >= 8000))
origin = {(e["pid"], e["id"]): e["args"]["data"]["startTime"] for e in trace if e["name"] == "Profile"}
threads = defaultdict(list)
for e in trace:
    if e["name"] == "ProfileChunk": threads[(e["pid"], e["id"])].append(e)
def label(frame):
    m = re.match(r"wasm-function\[(\d+)\]", frame["functionName"])
    if not m: return frame["functionName"] or "(anonymous)"
    r = names.get(m[1]); return f"#{m[1]}" if not r or not r["count"] else ("" if r["count"] == 1 else f"~{r['count']} ") + r["names"][0]
best = None
for key, chunks in threads.items():
    nodes = {}; at = origin.get(key, 0); samples = []
    for c in chunks:
        data = c["args"]["data"]
        for n in data.get("cpuProfile", {}).get("nodes", []): nodes[n["id"]] = n
        for i, d in zip(data.get("cpuProfile", {}).get("samples", []), data.get("timeDeltas", [])): at += d; samples.append((at, d / 1000, i))
    if any("wasm-function" in n["callFrame"]["functionName"] for n in nodes.values()):
        busy = sum(d for _, d, i in samples if nodes[i]["callFrame"]["functionName"] not in ("(idle)", "(root)", "(program)"))
        if best is None or busy > best[0]: best = (busy, nodes, samples)
busy, nodes, samples = best
stacks = {}
def stack(i):
    if i not in stacks:
        n = nodes[i]; stacks[i] = (stack(n["parent"]) if n.get("parent") in nodes else ()) + (label(n["callFrame"]),)
    return stacks[i]
own, tree = Counter(), Counter()
for _, d, i in samples:
    s = stack(i)
    if s[-1] in ("(idle)", "(root)", "(program)"): continue
    s = tuple(x for k, x in enumerate(s) if k == 0 or x != s[k - 1]); own[s[-1]] += d
    for k in range(1, len(s) + 1): tree[s[:k]] += d
print(f"worker busy {busy:.0f} ms; named own time {sum(v for k, v in own.items() if not k.startswith('#')) / busy:.0%}")
incl = Counter()
for _, d, i in samples:
    s = stack(i)
    if s[-1] not in ("(idle)", "(root)", "(program)"):
        for x in set(s): incl[x] += d
print("\nOWN"); [print(f"{v:8.1f} {k[:190]}") for k, v in own.most_common(28)]
print("\nINCLUSIVE, named"); [print(f"{v:8.1f} {k[:190]}") for k, v in [x for x in incl.most_common(260) if not x[0].startswith("#")][:60]]
json.dump([[list(k), v] for k, v in tree.items() if v >= busy * floor / 100], open(sys.argv[1] + ".tree.json", "w"))
