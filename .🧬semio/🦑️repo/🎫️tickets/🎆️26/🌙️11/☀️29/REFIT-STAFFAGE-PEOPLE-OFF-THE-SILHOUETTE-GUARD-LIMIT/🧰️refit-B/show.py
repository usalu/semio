"""🔦️ What a person draws and models under given ids at a scale: show.py <id> <scale> <id or prefix*>… prints per view the drawn shapes (kind, solid hint, bone, z, paint) and the body solids (kind, bone, number of sections, weights)."""
import json, sys, glob, fnmatch
name, scale, pats = sys.argv[1], sys.argv[2], sys.argv[3:]
path = glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]
a = json.load(open(path))["asset"]
hit = lambda i: any(fnmatch.fnmatch(i, p) for p in pats)
for v, shapes in a["representations"][scale]["geometry"].items():
    for s in shapes:
        if hit(s["id"]) or (("@" + s["bone"]) in pats):
            so = s.get("solid")
            print(f"{v:9} {s['id']}@{s['bone']} {s['role']} {s['kind']} z {s['z']} filled {s.get('filled')} tone {s.get('tone')} region {s.get('region')} hatch {s.get('hatch')} pen {s.get('penMm')} n {len(s.get('points', s.get('sections', [])))} solid {json.dumps({k: x for k, x in so.items()}) if so else None} {[k for k in s if k not in ('id','bone','role','kind','z','filled','tone','region','hatch','penMm','points','sections','solid','closed')]}")
for b in a["volumes"][scale]["body"]:
    if hit(b["id"]) or (("@" + b["bone"]) in pats):
        extra = {k: b[k] for k in b if k not in ("id", "kind", "bone", "material", "role", "tone", "sections")}
        print(f"BODY      {b['id']}@{b['bone']} {b['kind']} sections {len(b.get('sections', []))} {json.dumps(extra)[:300]}")
