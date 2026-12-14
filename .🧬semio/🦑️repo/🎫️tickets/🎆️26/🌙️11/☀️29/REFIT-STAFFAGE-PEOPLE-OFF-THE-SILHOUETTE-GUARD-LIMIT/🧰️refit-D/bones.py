"""🦴️ What a bone draws and what body it has, for the bones the group tier reports: bones.py <id|file.json> <scale> <bone>… prints per bone its body solids (kind, whether a loft states it, flags) and per view its drawn shapes (id, kind, sweep, depth, fill or stroke, whether it is the loft of the solid of its id), then the ops that would draw every statable solid of the bone as itself in the three views and the shapes of the bone that stand for no solid of their id."""
import glob, json, sys
name, scale, bones = sys.argv[1], sys.argv[2], sys.argv[3:]
path = name if name.endswith(".json") else glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]
asset = json.load(open(path))["asset"]
views = asset["representations"][scale]["geometry"]
CAPSULE = {"id", "kind", "bone", "material", "role", "tone", "p0", "p1", "r0", "r1", "weights", "tags", "slender"}
def statable(s):
    if s.get("repeat") is not None: return False
    if s["kind"] == "loft": return set((s.get("transform") or {}).keys()) <= {"translation", "rotation"}
    if s["kind"] == "ellipsoid": return True
    if s["kind"] == "capsule": return s.get("transform") is None and set(s.keys()) <= CAPSULE
    return False
ops = []
for bone in bones:
    solids = [s for s in asset["volumes"][scale]["body"] if s["bone"] == bone]
    print(f"1:{scale} {bone}")
    for s in solids:
        flags = "".join(f" {k}" for k in ("weights", "transform", "repeat", "slender", "sheet", "envelope", "texture") if s.get(k))
        print(f"   solid {s['id']} {s['kind']} {s['role']}{flags} {'statable' if statable(s) else 'NOT statable'}")
    ids = {s["id"] for s in solids}
    for view in ("elevation", "front", "plan"):
        row = []
        for q in views[view]:
            if q["bone"] != bone: continue
            row.append(f"{q['id']}({q['kind']}{'/' + q['solid']['kind'] + q['solid'].get('sweep', '') if q.get('solid') else ''}{'' if q.get('filled', True) else ' stroke'} z{q.get('z')}{'' if q['id'] in ids else ' NO-SOLID'})")
        print(f"   {view}: " + " ".join(row))
    drawn = {view: {q["id"]: q for q in views[view]} for view in views}
    first = next((s["id"] for s in solids if any(s["id"] in drawn[v] for v in drawn)), None)
    for s in solids:
        if not statable(s): continue
        if all(drawn[v].get(s["id"], {}).get("kind") == "loft" and drawn[v][s["id"]]["bone"] == bone for v in ("elevation", "front", "plan")): continue
        op = {"op": "loft", "scale": scale, "solid": s["id"]}
        if not any(s["id"] in drawn[v] for v in drawn): op["like"] = first
        ops.append(op)
print("[\n" + ",\n".join("  " + json.dumps(o) for o in ops) + "\n]")
