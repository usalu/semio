"""⏱️ Self and inclusive time of the guest worker in a V8 trace: per wasm-function index, per action window, with panic-site source hints.

usage: python3 -I bim-wall-edit-profile.py <edit.json> <component.wasm> [names.json {"index": "name"}]
"""
import collections, json, mmap, re, struct, sys

CORE, CORE_SIZE = 13618, 217978429

def leb(d, p):
    v = s = 0
    while True:
        b = d[p]; p += 1; v |= (b & 127) << s; s += 7
        if b < 128: return v, p

trace, component = sys.argv[1], sys.argv[2]
names = {int(k): v for k, v in json.load(open(sys.argv[3])).items()} if len(sys.argv) > 3 else {}
ev = json.load(open(trace)); ev = ev["traceEvents"] if isinstance(ev, dict) else ev
profiles = {(e["pid"], e["id"]): e for e in ev if e["name"] == "Profile"}
nodes, samples = collections.defaultdict(dict), collections.defaultdict(list)
clock = {k: e["args"]["data"]["startTime"] for k, e in profiles.items()}
for e in ev:
    if e["name"] == "ProfileChunk":
        k = (e["pid"], e["id"]); d = e["args"]["data"]; c = d.get("cpuProfile", {})
        for n in c.get("nodes", []): nodes[k][n["id"]] = n
        for s, t in zip(c.get("samples", []), d.get("timeDeltas", [])):
            clock[k] += t; samples[k].append((clock[k], s))
guest = max(samples, key=lambda k: sum("wasm://" in nodes[k][s]["callFrame"].get("url", "") for _, s in samples[k]))
module = collections.Counter(n["callFrame"].get("url") for n in nodes[guest].values() if n["callFrame"].get("url", "").startswith("wasm://")).most_common(1)[0][0]

open_, spans = {}, collections.defaultdict(list)
for e in sorted(ev, key=lambda e: e.get("ts", 0)):
    if e["name"].startswith("semio.hop."):
        k = (e["name"], e.get("id2", {}).get("local"))
        if e["ph"] == "b": open_[k] = e
        elif e["ph"] == "e" and k in open_:
            b = open_.pop(k)
            spans[e["name"][10:]].append((b["ts"], e["ts"], json.loads(b["args"].get("detail") or "{}")))

def chain(s):
    out = []
    while s is not None:
        n = nodes[guest][s]; out.append(n); s = n.get("parent")
    return out

def index(n):
    f = n["callFrame"]
    return int(f["functionName"][14:-1]) if f.get("url") == module and f["functionName"].startswith("wasm-function[") else None

series = samples[guest]
rows = [(t, series[i + 1][0] - t if i + 1 < len(series) else 0, s) for i, (t, s) in enumerate(series)]
chains = {s: chain(s) for _, _, s in rows}
wanted = {i for c in chains.values() for n in c if (i := index(n)) is not None}

f = open(component, "rb"); core = memoryview(mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ))[CORE:CORE + CORE_SIZE]
p, sections = 8, {}
while p < len(core):
    kind = core[p]; size, start = leb(core, p + 1); sections[kind] = (start, size); p = start + size
imported = 0
q = sections[2][0]; count, q = leb(core, q)
for _ in range(count):
    for _ in range(2):
        n, q = leb(core, q); q += n
    kind = core[q]; q += 1
    if kind == 0: imported += 1; _, q = leb(core, q)
    elif kind in (1, 2):
        q += kind == 1; flags, q = leb(core, q); _, q = leb(core, q)
        if flags & 1: _, q = leb(core, q)
    elif kind == 3: q += 2
    else: q += 1; _, q = leb(core, q)
segments = []
q = sections[11][0]; count, q = leb(core, q)
for _ in range(count):
    flags, q = leb(core, q); at = None
    if flags != 1:
        if flags == 2: _, q = leb(core, q)
        assert core[q] == 0x41; at, q = leb(core, q + 1); q += 1
    size, q = leb(core, q)
    if at is not None: segments.append((at, q, size))
    q += size

def memory(address, size):
    for at, start, length in segments:
        if at <= address and address + size <= at + length: return bytes(core[start + address - at:start + address - at + size])

def location(address):
    head = memory(address, 16)
    if not head: return
    pointer, length, line, column = struct.unpack("<4I", head)
    if not (4 < length < 400 and 0 < line < 100000 and column < 1000): return
    text = memory(pointer, length)
    if text and text.endswith(b".rs"): return text.decode("utf-8", "replace")

constant = re.compile(rb"\x41([\x80-\xff]{4}[\x00-\x0f])")
hints = {}
q = sections[10][0]; count, q = leb(core, q)
for i in range(imported, imported + count):
    size, q = leb(core, q)
    if i in wanted:
        found = collections.Counter()
        for m in constant.finditer(core, q, q + size):
            path = location(leb(m[1], 0)[0])
            if path: found[path] += 1
        hints[i] = found
    q += size

def short(path):
    if "/rustc/" in path or path.startswith("library/"): return None
    return path

own = {i: collections.Counter({s: c for p_, c in h.items() if (s := short(p_))}) for i, h in hints.items()}

def label(i):
    if i in names: return names[i]
    top = own.get(i)
    return f"[{i}]" + (f" ~{top.most_common(1)[0][0]}" if top else "")

def kind(n):
    i = index(n)
    if i is not None: return "guest wasm"
    f = n["callFrame"]
    if f["functionName"] in ("(idle)", "(program)", "(garbage collector)", "(root)"): return f["functionName"]
    return "other wasm" if f.get("url", "").startswith("wasm://") else "js/native"

SESSION = "🕸️model-graph/📡️session/🦀️.rs"
stepping = {i for i, h in hints.items() if any(p.endswith(SESSION) for p in h)}
inference, under = collections.Counter(), collections.Counter()

def window(t):
    for name in ("channel", "refresh"):
        for a, b, d in spans[name]:
            if a <= t < b: return f"{d.get('actionId') or 'refresh ' + d.get('scope', '?')} @{(a - series[0][0]) / 1000:.0f}ms"
    return "no open action or refresh span"

kinds, selfs, incl, windows, turns = (collections.Counter() for _ in range(5))
hinted_self, hinted_incl = collections.Counter(), collections.Counter()
window_self = collections.defaultdict(collections.Counter)
stacks = collections.Counter()
for t, dt, s in rows:
    c = chains[s]; k = kind(c[0]); kinds[k] += dt
    if k == "(idle)": continue
    w = window(t); windows[w] += dt
    i = index(c[0])
    leaf = label(i) if i is not None else f"{k}: {c[0]['callFrame']['functionName']}"
    selfs[leaf] += dt; window_self[w][leaf] += dt
    ids = [j for n in c if (j := index(n)) is not None]
    for j in set(ids): incl[j] += dt
    top = own.get(i)
    if stepping & set(ids):
        inference[w] += dt
        under[top.most_common(1)[0][0].rsplit("/src/", 1)[0] if top else "unhinted"] += dt
    hinted_self[top.most_common(1)[0][0].rsplit("/src/", 1)[0] if top else "unhinted"] += dt
    for crate in {path.rsplit("/src/", 1)[0] for j in ids for path in own.get(j, ())}: hinted_incl[crate] += dt
    stacks[tuple(ids[::-1])] += dt

busy = sum(v for k, v in kinds.items() if k != "(idle)")
ms = lambda v: f"{v / 1000:.0f}"
total = sum(kinds.values())
print(f"samples {len(rows)}, span {ms(total)} ms, busy {ms(busy)} ms")
print("kinds:", ", ".join(f"{k} {ms(v)}" for k, v in kinds.most_common()))
print(f"sampled guest functions {len(wanted)}, with a workspace panic-site hint {sum(bool(own.get(i)) for i in wanted)}, named {len(wanted & names.keys())}")
for title, table, limit in (("action windows", windows, 14), ("self", selfs, 30), ("self by hinted source crate", hinted_self, 15), ("inclusive by hinted source crate (overlapping)", hinted_incl, 25)):
    print(f"\n## {title}")
    for key, v in table.most_common(limit): print(f"{ms(v):>6} {100 * v / busy:5.1f}%  {key}")
print(f"\n## under a function holding step_cold's panic sites {sorted(stepping)}: {ms(sum(inference.values()))} ms")
for w, v in inference.most_common(5): print(f"{ms(v):>6} of {ms(windows[w])} in {w}")
print("self by hint under it:")
for key, v in under.most_common(8): print(f"{ms(v):>6}  {key}")
print("\n## inclusive by function")
for j, v in incl.most_common(45): print(f"{ms(v):>6} {100 * v / busy:5.1f}%  {label(j)}")
print("\n## self per window")
for w, v in windows.most_common(8):
    print(w, ms(v), "|", ", ".join(f"{k} {ms(x)}" for k, x in window_self[w].most_common(4)))
print("\n## common prefix and hottest stacks (hinted frames)")
for stack, v in stacks.most_common(4):
    print(ms(v), " > ".join(map(label, stack[:60])))
