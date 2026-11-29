"""📋️ The body solids of one scale of a person beside the drawn shapes of the same id: list.py <id> <scale> [filter] prints per body solid its bone, kind, role and flags, and per view the kind, solid hint and bone of the drawn shape of that id; then the drawn shapes without a solid of their id."""
import glob, json, sys
name, scale = sys.argv[1], sys.argv[2]
pick = sys.argv[3] if len(sys.argv) > 3 else ""
asset = json.load(open(glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
views = asset["representations"][scale]["geometry"]
def drawn(view, sid):
    out = []
    for s in views[view]:
        if s["id"] == sid:
            hint = s.get("solid")
            out.append(f"{s['kind']}{'/' + hint['kind'][:3] + hint.get('sweep', '') if hint else ''}@{s['bone']}{'' if s.get('filled', True) else ' stroke'} {s['role'][0]}")
    return ",".join(out) or "-"
ids = set()
for b in asset["volumes"][scale]["body"]:
    ids.add(b["id"])
    if pick not in b["id"] and pick not in b["bone"]: continue
    flags = "".join(f" {k}" for k in ("weights", "transform", "repeat", "slender", "sheet", "envelope", "texture") if b.get(k))
    print(f"{b['id']:28} {b['bone']:14} {b['kind']:9} {b['role']:7}{flags:20} | e {drawn('elevation', b['id']):26} f {drawn('front', b['id']):26} p {drawn('plan', b['id'])}")
print("drawn without a solid of their id:")
for view, shapes in views.items():
    print(" ", view, ", ".join(f"{s['id']}@{s['bone']}({s['kind']}{'' if s.get('filled', True) else ' stroke'} {s['role'][0]})" for s in shapes if s["id"] not in ids and (pick in s["id"] or pick in s["bone"])))
