"""🧾️ The numbers of the report of lane REFIT-A: report.py prints, per person, the guard before (`$GEN/before/guard-<id>.txt`) and after (`$GEN/proof/<id>.txt`) as markdown rows (largest distance per scale and view with the share of its limit, the lowest IoU, the largest bounding-box error), then the proof lines and the op counts."""
import glob, hashlib, json, os, re
A = os.path.dirname(os.path.abspath(__file__))
GEN = os.path.join(os.path.dirname(A), "🗑️generated", "A")
people = open(os.path.join(A, "people.txt")).read().split()
def guard(path):
    out = {}
    if not os.path.exists(path): return out
    for line in open(path).read().splitlines():
        m = re.match(r"^(\S+) 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if not m: continue
        scale = int(m.group(2)); feature = 7.5 * scale / 50
        box = max(abs(float(p.rstrip("!").split("/")[0]) - float(p.rstrip("!").split("/")[1])) * 1000 / feature for p in m.group(3).split())
        views = {v: (float(iou), float(mm)) for v, iou, mm in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(4))}
        out[scale] = (views, box)
    return out
def cell(g, scale):
    if scale not in g: return "–"
    views, _ = g[scale]
    return " / ".join(f"{views[v][1]:.1f}" for v in ("elevation", "front", "plan")) + f" ({max(views[v][1] for v in views) / (15 * scale / 50):.0%})"
print("| Person | 1:50 before | 1:50 after | 1:100 before | 1:100 after | 1:200 before | 1:200 after | 1:500 before | 1:500 after |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
worst = []
for name in people:
    b, a = guard(os.path.join(GEN, "before", f"guard-{name}.txt")), guard(os.path.join(GEN, "proof", f"{name}.txt"))
    print(f"| `{name}` | " + " | ".join(f"{cell(b, s)} | {cell(a, s)}" for s in (50, 100, 200, 500)) + " |")
    for s in a:
        share = max(v[1] for v in a[s][0].values()) / (15 * s / 50)
        if max(v[1] for v in a[s][0].values()) > 0.75 * 15 * s / 50 + 0.05: worst.append((name, s, f"{share:.0%}"))
        if s in b:
            for v in a[s][0]:
                if a[s][0][v][0] < b[s][0][v][0] - 5e-5: worst.append((name, s, f"IoU {v} {b[s][0][v][0]} -> {a[s][0][v][0]}"))
            if a[s][1] > b[s][1] + 1e-3: worst.append((name, s, f"box {b[s][1]:.2f} -> {a[s][1]:.2f} of the limit"))
print("\nabove 75 % or lost margin:", worst or "none")
print("\n| Person | IoU lowest before → after | Box error largest (share of limit) before → after | Ops | File before → after |\n| --- | --- | --- | --- | --- |")
for name in people:
    b, a = guard(os.path.join(GEN, "before", f"guard-{name}.txt")), guard(os.path.join(GEN, "proof", f"{name}.txt"))
    low = lambda g: min((v[0] for s in g for v in g[s][0].values()), default=0)
    box = lambda g: max((g[s][1] for s in g), default=0)
    ops = json.load(open(os.path.join(A, "ops", f"{name}.json")))
    kinds = ", ".join(f"{sum(1 for o in ops if o['op'] == k)} {k}" for k in ("loft", "trace", "discs", "set", "remove") if any(o["op"] == k for o in ops))
    proof = open(os.path.join(GEN, "proof", f"{name}.txt")).read() if os.path.exists(os.path.join(GEN, "proof", f"{name}.txt")) else ""
    backup = os.path.join(GEN, "backup", f"{name}.json")
    first = hashlib.sha256(open(backup, "rb").read()).hexdigest()[:16] if os.path.exists(backup) else "?"
    now = re.search(r"sha-256 (\w+), (\d+) bytes", proof)
    print(f"| `{name}` | {low(b):.4f} → {low(a):.4f} | {box(b):.0%} → {box(a):.0%} | {kinds} | `{first}` → `{now.group(1) if now else '?'}` ({now.group(2) if now else '?'} bytes) |")
print("\n| Person | Gate | Scan | Guard, validate, sweep | Check CLI | Matrix | model-catalog |\n| --- | --- | --- | --- | --- | --- | --- |")
for name in people:
    path = os.path.join(GEN, "proof", f"{name}.txt")
    t = open(path).read() if os.path.exists(path) else ""
    f = lambda pattern: (re.search(pattern, t) or [None, "–"])[1]
    patterns = [r"gate exit \d+ (hard findings: \d+)", r"scan exit \d+ \[scan\] 1 assets: (\d+ clean)", r"silhouette: (\w+)", r"validate: (\d+ issues)", r"sweep: (\d+ findings)", r"check: exit \d+ (.)", r"matrix exit \d+ \[matrix\] (\d+ cells: \d+ ok, \d+ unavailable, \d+ fail)", r"model-catalog exit \d+ \(\d+ s\):\s+Tests (.*)"]
    g = [f(q) for q in patterns]
    print(f"| `{name}` | {g[0]} | {g[1]} | {g[2]}, {g[3]}, {g[4]} | {g[5]} | {g[6]} | {g[7]} |")
