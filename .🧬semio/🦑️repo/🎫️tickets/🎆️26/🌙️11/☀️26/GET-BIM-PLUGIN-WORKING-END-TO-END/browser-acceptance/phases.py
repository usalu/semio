"""🧮️ Sorts every worker sample of a browser trace into one phase, by the function nearest the root that names one. usage: python3 -I phases.py <trace.json> <names.json> <edits in the trace>"""
import json, re, sys
from collections import Counter, defaultdict
trace, names, edits = json.load(open(sys.argv[1]))["traceEvents"], json.load(open(sys.argv[2])), int(sys.argv[3])
PHASES = [
    ("inference", r"with_inference_session|inference|analyse"),
    ("render: scene, tree, surfaces", r"::render|scene_surface|build_node|ui_tree|dirty_poll|surface_visible|retained_surface|window_engagements|window_measures|panel"),
    ("serialize and publish patches", r"patch|publish|to_json|pack_json|native_encoding|wire_page|postcard"),
    ("receive: decode the request", r"native_decoding|decode_state|native_decoder|original_receiving_outcome|NativeReceive|native_receiving|NativeValueSource|receiver_protocol"),
    ("clone retained values", r"retained_clone|RetainedClone"),
    ("retire old values", r"retirement|Retirement|close_original|close_maintenance|cleanup"),
    ("store, history, mutation", r"durable|journal|artifact_store|apply_model|mutation::|history|os_store|commit"),
]
PHASES = [(n, re.compile(p)) for n, p in PHASES]
TYPES = re.compile(r"(?:Set|Delete|Create|Add|Move)[A-Z][A-Za-z]+|mutations::[a-z_:]+")
def frame(f):
    m = re.match(r"wasm-function\[(\d+)\]", f["functionName"])
    if not m: return "js", f["functionName"] or "(anonymous)"
    r = names.get(m[1])
    if not r or not r["count"] or (r["size"] or 0) < 60: return "wasm", ""
    return "wasm", TYPES.sub("", r["names"][0]) if r["count"] > 1 else r["names"][0]
origin = {(e["pid"], e["id"]): e["args"]["data"]["startTime"] for e in trace if e["name"] == "Profile"}
threads = defaultdict(list)
for e in trace:
    if e["name"] == "ProfileChunk": threads[(e["pid"], e["id"])].append(e)
best = None
for key, chunks in threads.items():
    nodes, at, samples = {}, origin.get(key, 0), []
    for c in chunks:
        data = c["args"]["data"]
        for n in data.get("cpuProfile", {}).get("nodes", []): nodes[n["id"]] = n
        for i, d in zip(data.get("cpuProfile", {}).get("samples", []), data.get("timeDeltas", [])): at += d; samples.append((at, d / 1000, i))
    wasm = sum(d for _, d, i in samples if "wasm-function" in nodes[i]["callFrame"]["functionName"])
    if wasm and (best is None or wasm > best[0]): best = (wasm, nodes, samples)
_, nodes, samples = best
memo = {}
def path(i):
    if i not in memo: n = nodes[i]; memo[i] = (path(n["parent"]) if n.get("parent") in nodes else ()) + (frame(n["callFrame"]),)
    return memo[i]
phase, view, unnamed, leaf = Counter(), Counter(), 0.0, defaultdict(Counter)
total = 0.0
for _, d, i in samples:
    p = path(i)
    if p[-1][1] in ("(idle)", "(root)", "(program)"): continue
    total += d
    inside = [n for k, n in p if k == "wasm"]
    if not inside: found = "host JavaScript in the worker"
    else:
        found = next((name for n in inside if n for name, rx in PHASES if rx.search(n)), None) or ("other, named" if any(inside) else "unnamed functions only")
    phase[found] += d
    if any("ViewModel" in n for n in inside): view[found] += d
    leaf[found]["JS import " + p[-1][1] if p[-1][0] == "js" and inside else next((n for n in reversed(inside) if n), "?")] += d
print(f"{total / edits:.0f} ms of worker time per edit ({edits} edits)")
for n, v in phase.most_common():
    print(f"{v / edits:7.0f} ms {v / total:5.0%}  {n}" + (f"   (ViewModel in the stack: {view[n] / edits:.0f} ms)" if view[n] else ""))
    for k, x in leaf[n].most_common(4): print(f"              {x / edits:6.1f}  {k[:130]}")
