"""🤝️ Merges what a look found into the recipe of a person: auto.py <cluster folder> <cover file> <id> [share] reads the clusters above `share` (default 0.7) of the limit (`plan.py` logic) and the `cover.ts` lines of their shapes and solids, and adds to `people/<id>.json`: a located shape that is one loft of the body → `lofts` (with its twin of the other side, and the stacked pieces of both → `removes`); a straight slender box → `tubes`; a shape that stands for several solids of its bone (those it holds to 70 %, and the orphans it holds to 30 % that no other shape holds) → `bodies`: the shape becomes its own solid (or the first loft among them) and every other solid a shape of its own under it, the same body in every view (an outline of one view alone is a different body in the other views and fails the multiview scan in the poses); a solid next to a cluster that lies under no shape to 60 % → `adds` (a loft) or `bodies` (another kind). It never removes what the recipe holds. What no rule covers is printed for the hand: strokes beside a cluster, shapes that are lofts already, shapes without a solid. The trial copy is read when it exists (`$GEN/try/<id>.json` as the third argument's sibling), else the catalog file."""
import glob, json, os, re, sys
folder, cover, name = sys.argv[1:4]
share = float(sys.argv[4]) if len(sys.argv) > 4 else 0.7
here = os.path.dirname(os.path.abspath(__file__))
trial = os.path.join(folder, f"{name}.json")
a = json.load(open(trial if os.path.exists(trial) else glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
path = os.path.join(here, "people", f"{name}.json")
recipe = json.load(open(path)) if os.path.exists(path) else {}
before = json.dumps(recipe, sort_keys=True)
VIEWS = ("elevation", "front", "plan")
def geometry(scale): return a["representations"][scale]["geometry"]
def body(scale): return {b["id"]: b for b in a["volumes"][scale]["body"]}
def drawn(scale, sid): return [s for v in VIEWS for s in geometry(scale)[v] if s["id"] == sid]
def push(key, scale, item):
    target = recipe.setdefault(key, {}).setdefault(scale, [])
    if item not in target: target.append(item)
def bodies(scale, sid, solids, like=None):
    b = body(scale)
    main = sid if sid in solids else next((x for x in solids if b[x]["kind"] == "loft"), solids[0])
    have = {tuple(x[:2]) for x in recipe.get("bodies", {}).get(scale, [])}
    for one in solids:
        entry = [sid, one] if one == main and like is None else [one, one, like or sid]
        if tuple(entry[:2]) not in have and not (entry[0] == entry[1] and entry[0] in recipe.get("lofts", {}).get(scale, [])): push("bodies", scale, entry)
def loft(scale, sid):
    b = body(scale)
    twin = sid[:-2] + ("-r" if sid.endswith("-l") else "-l") if re.search(r"-[lr]$", sid) else sid
    for one in sorted({sid, twin}):
        shapes = drawn(scale, one)
        if not shapes or one not in b or b[one]["kind"] != "loft" or all(s["kind"] == "loft" for s in shapes): continue
        push("lofts", scale, one)
        for v in VIEWS:
            for s in geometry(scale)[v]:
                if re.match(re.escape(one) + r"-(fill-\w+|\d+|l\d+)$", s["id"]) and s["id"] not in b:
                    target = recipe.setdefault("removes", {}).setdefault(scale, {}).setdefault(v, [])
                    if s["id"] not in target: target.append(s["id"])
manual = []
# strokes beside clusters
scale = view = None
for file in sorted(glob.glob(os.path.join(folder, f"{name}-*-*.txt")) + glob.glob(os.path.join(folder, f"guard-{name}.txt"))):
    lines = open(file).read().splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^(?:== |\S+ )1:(\d+) (elevation|front|plan): largest distance", line)
        if m: scale, view = m.group(1), m.group(2); continue
        m = re.match(r"^#\d+ \d+ cells, worst ([\d.]+) mm at (\(.*?\)) on the (\w+) boundary \((\d+) drawn, (\d+) volume", line)
        if not (m and scale) or float(m.group(1)) < share * 15 * int(scale) / 50: continue
        strokes = [part.split("@")[0] for part in lines[i + 1].split(": ", 1)[1].split("; ") if "(stroke)" in part and (" in " in part or int(re.search(r"(\d+)mm$", part).group(1)) <= 6 * int(scale) / 50)]
        if strokes: manual.append(f"1:{scale} {view} {m.group(1)} mm at {m.group(2)} {m.group(3)} {m.group(4)}d/{m.group(5)}v: strokes {', '.join(strokes)}")
for line in open(cover).read().splitlines():
    m = re.match(r"^(\d+) (\w+) (\+?)(\S+?)(?:@(\S+) (\S+))?(?: \((\S+)\))?: (.*)$", line)
    if not m: continue
    scale, view, plus, sid, bone, kind, _, rest = m.groups()
    b = body(scale)
    fit = max(1, int(scale) // 50)
    if plus:
        best = re.findall(r"([\w-]+) (\d+)%", rest)
        if sid not in b or (best and int(best[0][1]) >= 60) or any(s["id"] == sid for s in geometry(scale)[view]): continue
        like = best[0][0] if best else None
        if like is None: manual.append(f"1:{scale} {view}: solid {sid} ({b[sid]['kind']}@{b[sid]['bone']}) is under no shape at all"); continue
        if b[sid]["kind"] == "loft":
            if not any(x[0] == sid for x in recipe.get("adds", {}).get(scale, [])): push("adds", scale, [sid, like])
        else: bodies(scale, sid, [sid], like)
        continue
    if kind is None: manual.append(f"1:{scale} {view}: {sid}: {rest[:90]}"); continue
    held = re.findall(r"([\w-]+)\((\w+)@([\w-]+)\)", rest.split(" | ")[0])
    others = [h[0] for h in held if h[0] != sid and (h[2] == bone or h[0].startswith(sid + "-"))]
    others += [o for o in re.findall(r"orphan ([\w-]+) \d+%", rest) if o in b and o != sid and o not in others and (b[o]["bone"] == bone or o.startswith(sid + "-"))]
    own = b.get(sid)
    if kind.startswith("loft"): manual.append(f"1:{scale} {view}: {sid} is a loft already and stands for {rest[:120]}")
    elif own is not None and own["kind"] == "loft" and not others: loft(scale, sid)
    elif own is not None and own["kind"] == "box" and own.get("slender") and not others: push("tubes", scale, sid)
    elif own is not None or others: bodies(scale, sid, ([sid] if own is not None else []) + others)
    else: manual.append(f"1:{scale} {view}: {sid} ({kind}) holds no solid of its bone: {rest[:90]}")
after = json.dumps(recipe, sort_keys=True)
if after != before: open(path, "w").write(json.dumps(recipe, indent=2, ensure_ascii=False) + "\n")
print(f"{name}: recipe {'grew' if after != before else 'unchanged'}")
for text in sorted(set(manual)): print("  by hand: " + text)
