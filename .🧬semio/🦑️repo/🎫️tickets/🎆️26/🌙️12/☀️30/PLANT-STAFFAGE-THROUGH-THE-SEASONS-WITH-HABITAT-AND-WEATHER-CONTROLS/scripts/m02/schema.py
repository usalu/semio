"""🧪️ Validates season drafts against the normative schema with jsonschema, and the tissue rules the engine check states (disjoint tissues, every stage lists every tissue, known materials): `python schema.py <staffage> <asset>=<draft.json> …`."""
import json, sys, os
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

root = sys.argv[1]
def load(p): return json.load(open(p, encoding="utf8"))
schema = load(os.path.join(root, "🧬️schema/🍂️season/🔣️.json"))
registry = Registry()
for folder, _, files in os.walk(os.path.join(root, "🧬️schema")):
    for name in files:
        if name.endswith(".json"):
            doc = load(os.path.join(folder, name))
            if isinstance(doc, dict) and "$id" in doc: registry = registry.with_resource(doc["$id"], Resource.from_contents(doc))
bad = 0
for pair in sys.argv[2:]:
    asset, path = pair.split("=", 1)
    season = load(path)
    errors = sorted(Draft202012Validator(schema, registry=registry).iter_errors(season), key=lambda e: list(e.path))
    plant = load(os.path.join(root, "🗂️catalog/🌳️vegetation", asset, "🔣️.json"))["asset"]
    s = season["season"]
    notes = [f"schema {'/'.join(map(str, e.path))}: {e.message[:160]}" for e in errors[:8]]
    materials = {m["id"] for m in plant["materials"]} | {m["id"] for m in s["materials"]}
    holds = lambda t, solid: solid["material"] in t["materials"] and ("ids" not in t or any(solid["id"].startswith(i) for i in t["ids"]))
    for scale, volume in plant["volumes"].items():
        twice = [x["id"] for x in volume.get("body", []) if sum(holds(t, x) for t in s["tissues"]) > 1]
        free = [x["id"] for x in volume.get("body", []) if "leaf" in x["material"] and not any(holds(t, x) for t in s["tissues"])]
        if twice: notes.append(f"1:{scale}: {len(twice)} solids in two tissues, e.g. {twice[0]}")
        if free: notes.append(f"1:{scale}: {len(free)} leaf solids in no tissue, e.g. {free[0]}")
    for scale, rep in plant["representations"].items():
        for view, shapes in rep.get("geometry", {}).items():
            loose = [x["id"] for x in shapes if "leaf" in (x.get("material") or "") and not any(any(x["id"].startswith(p) for p in t.get("strokes", []) + t.get("ids", [])) or ("ids" not in t and x.get("material") in t["materials"]) for t in s["tissues"])]
            if loose: notes.append(f"1:{scale} {view}: {len(loose)} leaf shapes owned by no tissue, e.g. {loose[0]}")
    for st in s["stages"]:
        for t in s["tissues"]:
            if t["id"] not in st["tissues"]: notes.append(f"stage {st['stage']}: tissue {t['id']} not listed")
        for look in list(st["tissues"].values()) + list(st["parts"].values()):
            m = look.get("material"); ms = [m] if isinstance(m, str) else (m or [])
            for x in ms:
                if x not in materials: notes.append(f"stage {st['stage']}: unknown material {x}")
        for p in st["parts"]:
            if p not in {q["id"] for q in s["parts"]}: notes.append(f"stage {st['stage']}: unknown part {p}")
    print(asset, "ok" if not notes else "\n  " + "\n  ".join(notes)); bad += len(notes)
sys.exit(1 if bad else 0)
