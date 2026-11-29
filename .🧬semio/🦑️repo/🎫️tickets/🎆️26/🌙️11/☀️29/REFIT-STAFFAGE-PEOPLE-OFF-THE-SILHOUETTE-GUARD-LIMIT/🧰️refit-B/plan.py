"""🗒️ The refit candidates of a person from cluster files: plan.py <folder> <id> [share] lists per scale the drawn shapes named in or next to (within 3 mm at 1:50, scaled) a cluster above `share` (default 0.7) of the limit, each with the views that name it, whether a body solid of the same id exists and its kind, and the solids next to those clusters that no shape of the same id draws in that view."""
import glob, json, os, re, sys
folder, name, share = sys.argv[1], sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 0.7
a = json.load(open(glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
shapes, solids = {}, {}
scale = view = None
for path in sorted(glob.glob(os.path.join(folder, f"{name}-*-*.txt")) + glob.glob(os.path.join(folder, f"guard-{name}.txt"))):
    lines = open(path).read().splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^(?:== |\S+ )1:(\d+) (elevation|front|plan): largest distance", line)
        if m: scale, view = m.group(1), m.group(2); continue
        m = re.match(r"^#\d+ \d+ cells, worst ([\d.]+) mm at .* on the (\w+) boundary", line)
        if not (m and scale) or float(m.group(1)) < share * 15 * int(scale) / 50: continue
        near = 3 * int(scale) / 50
        for part in lines[i + 1].split(": ", 1)[1].split("; "):
            pm = re.match(r"(\S+)@(\S+) (.*?)(\d+)mm$", part)
            if pm and (" in " in " " + pm.group(3) or int(pm.group(4)) <= near) and "(stroke)" not in part: shapes.setdefault((scale, pm.group(1)), set()).add(f"{view[0]}{m.group(2)[0]}{m.group(1)}")
        for part in lines[i + 2].split(": ", 1)[1].split("; "):
            pm = re.match(r"(\S+)@(\S+) (\d+)mm$", part)
            if pm and int(pm.group(3)) <= near: solids.setdefault((scale, pm.group(1)), set()).add(f"{view[0]}{m.group(2)[0]}{m.group(1)}")
for (scale, sid), where in sorted(shapes.items()):
    body = {b["id"]: b for b in a["volumes"][scale]["body"]}
    kinds = {v[0]: [f"{s['kind']}{'/' + s['solid']['kind'][:3] + s['solid'].get('sweep', '') if s.get('solid') else ''}" for s in a["representations"][scale]["geometry"][v] if s["id"] == sid] for v in ("elevation", "front", "plan")}
    sib = sorted({s["id"] for v in ("elevation", "front", "plan") for s in a["representations"][scale]["geometry"][v] if s["id"].startswith(sid + "-") and s["id"] not in body})
    print(f"1:{scale} SHAPE {sid}: {' '.join(sorted(where))} | drawn {kinds} | body {body[sid]['kind'] + '@' + body[sid]['bone'] if sid in body else '-'} {('pieces ' + ','.join(sib)) if sib else ''}")
for (scale, sid), where in sorted(solids.items()):
    drawn = {v[0] for v in ("elevation", "front", "plan") if any(s["id"] == sid for s in a["representations"][scale]["geometry"][v])}
    missing = sorted({w[0] for w in where} - drawn)
    body = {b["id"]: b for b in a["volumes"][scale]["body"]}
    if missing: print(f"1:{scale} SOLID {sid} ({body[sid]['kind']}@{body[sid]['bone']}) not drawn by id in {missing}: {' '.join(sorted(where))}")

spec = sorted({f"{scale}:{ {'e':'elevation','f':'front','p':'plan'}[w[0]] }:{sid}" for (scale, sid), where in shapes.items() for w in where} | {f"{scale}:{ {'e':'elevation','f':'front','p':'plan'}[w[0]] }:+{sid}" for (scale, sid), where in solids.items() for w in where})
print("COVER " + " ".join(spec))
