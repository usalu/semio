"""📊️ Before and after of the guard per person as Markdown: table.py <before folder> <after folder> <id>… reads the guard lines of `guard-<id>.txt` in both folders (after: also `<id>-measure.log` of a proof folder) and prints per person one row per scale and view with IoU and largest distance before → after, the share of the limit after, and the bounding box error per axis in mm before → after."""
import os, re, sys
before, after, names = sys.argv[1], sys.argv[2], sys.argv[3:]
def read(folder, name):
    for file in (f"guard-{name}.txt", f"{name}-measure.log"):
        path = os.path.join(folder, file)
        if os.path.exists(path): break
    else: return {}
    out = {}
    for line in open(path).read().splitlines():
        m = re.match(r"^\S+ 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if not m: continue
        box = [abs(float(p.rstrip("!").split("/")[0]) - float(p.rstrip("!").split("/")[1])) * 1000 for p in m.group(2).split()]
        out[int(m.group(1))] = (box, {v: (float(i), float(d)) for v, i, d in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(3))})
    return out
for name in names:
    b, a = read(before, name), read(after, name)
    print(f"\n### `{name}`\n\n| Scale | View | IoU before → after | Distance before → after (limit) | Share after | Box error w / h / d before → after (limit) |\n| --- | --- | --- | --- | --- | --- |")
    for scale in sorted(b):
        limit = 15 * scale / 50
        for k, view in enumerate(("elevation", "front", "plan")):
            (bi, bd), (ai, ad) = b[scale][1][view], a.get(scale, (None, {}))[1].get(view, (float("nan"), float("nan")))
            box = " / ".join(f"{x:.1f} → {y:.1f}" for x, y in zip(b[scale][0], a.get(scale, ([float("nan")] * 3,))[0])) + f" mm ({limit / 2:g})" if k == 0 else ""
            mark = " **" if bd / limit > 0.7545 else " "
            print(f"| 1:{scale} | {view} | {bi:.4f} → {ai:.4f} |{mark}{bd:.1f} → {ad:.1f} mm{mark.strip()} ({limit:g}) | {ad / limit:.0%} | {box} |")
