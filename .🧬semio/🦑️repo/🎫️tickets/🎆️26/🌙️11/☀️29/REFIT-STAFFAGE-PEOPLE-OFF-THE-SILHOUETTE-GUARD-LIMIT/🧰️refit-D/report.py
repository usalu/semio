"""🧾️ The tables of the final report from what the lane measured: report.py prints (markdown) per person the largest share of a distance limit before the ticket (`$GEN/was`) and now (`$GEN/proof/m-<id>`), the lowest IoU before and now with every view that fell, the proof chain of `$GEN/proof/<id>.txt` against the digest of the catalog file of this moment, and the digests along the history (`$GEN/digests-history.txt`)."""
import glob, hashlib, os, re
K = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GEN = os.path.join(K, "🗑️generated", "D")
C = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
people = open(os.path.join(K, "🧰️refit-D", "people.txt")).read().split()
def read(path):
    out = {}
    if not os.path.exists(path): return out
    for line in open(path):
        m = re.match(r"^(\S+) 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if m:
            for view, iou, mm in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(4)): out[(int(m.group(2)), view)] = (float(iou), float(mm))
    return out
def share(values):
    return max(((mm - 0.05) / (15 * s / 50) for (s, v), (iou, mm) in values.items()), default=0)
def worst(values):
    return "; ".join(f"1:{s} {'/'.join(f'{values[(s, v)][1]:.1f}' for v in ('elevation', 'front', 'plan') if (s, v) in values)}" for s in (50, 100, 200, 500) if (s, "elevation") in values)
print("| Person | Before: mm side/front/plan per scale | Largest share before | Now | Largest share now | Lowest IoU before → now | Views with lower IoU |")
print("| --- | --- | --- | --- | --- | --- | --- |")
for a in people:
    b, n = read(os.path.join(GEN, "was", f"guard-{a}.txt")), read(os.path.join(GEN, "proof", f"m-{a}", f"guard-{a}.txt"))
    if not n: print(f"| `{a}` | {worst(b)} | {share(b):.0%} | – | – | – | – |"); continue
    falls = [f"1:{s} {v} {b[(s, v)][0]:.4f} → {n[(s, v)][0]:.4f}" for (s, v) in sorted(n) if (s, v) in b and n[(s, v)][0] < b[(s, v)][0] - 0.00005]
    print(f"| `{a}` | {worst(b)} | {share(b):.0%} | {worst(n)} | {share(n):.0%} | {min(x[0] for x in b.values()):.4f} → {min(x[0] for x in n.values()):.4f} | {'; '.join(falls) or 'none'} |")
print()
print("| Person | Digest now | Proof on that digest | Gate | Scan | Guard, validate, sweep | Check CLI | Matrix | Exact largest share |")
print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
for a in people:
    f = glob.glob(f"{C}/*/{a}/🔣️.json")[0]
    h = hashlib.sha256(open(f, "rb").read()).hexdigest()[:16]
    p = os.path.join(GEN, "proof", f"{a}.txt")
    t = open(p).read() if os.path.exists(p) else ""
    def line(prefix):
        m = re.search(rf"^{prefix}.*$", t, re.M)
        return m.group(0) if m else ""
    gate = "0 hard" if "gate exit 0 hard findings: 0" in t else (line("gate")[:40] or "–")
    scan = "clean" if re.search(r"^scan exit 0 .*1 clean", t, re.M) else (line("scan")[:40] or "–")
    guard = "OK, 0, 0" if all(k in t for k in ("silhouette: OK", "validate: 0 issues", "sweep: 0 findings")) else ("–" if not t else "NOT CLEAN")
    check = "✓" if "check: exit 0 ✓" in t else ("–" if not t else "✗")
    m = re.search(r"cells: (\d+) ok, (\d+) unavailable, (\d+) fail.*status (\{.*?\})", line("matrix"))
    matrix = f"{m.group(3)} fail; {m.group(4)}" if m else "–"
    e = os.path.join(GEN, "exact", f"{a}.txt")
    et = open(e).read() if os.path.exists(e) else ""
    em = re.search(r"largest share ([\d.]+%) (\w+)", et) if f"sha-256 {h}" in et else None
    print(f"| `{a}` | `{h}` | {'yes' if f'sha-256 {h},' in t and 'same file at the end: yes' in t else 'NO'} | {gate} | {scan} | {guard} | {check} | {matrix} | {em.group(1) + ' ' + em.group(2) if em else '–'} |")
