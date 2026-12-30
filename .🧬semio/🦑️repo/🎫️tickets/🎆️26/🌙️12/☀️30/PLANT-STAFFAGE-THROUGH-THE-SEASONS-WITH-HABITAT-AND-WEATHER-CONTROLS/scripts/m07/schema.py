"""🧾️ Validates season files against the season schema with jsonschema (when installed) and restates the tissue rules of the check that need no engine: `python3 schema.py <asset> <season.json>…` (pairs). Light: for the time the render server is busy."""
import json, sys
from pathlib import Path
try:
    from jsonschema import Draft202012Validator
    from referencing import Registry, Resource
except ImportError:
    Draft202012Validator = None
S = Path("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage")
docs = [json.loads((S / p).read_text()) for p in ("🧬️schema/🔣️.json", "🧬️schema/🎭️style/🔣️.json", "🧬️schema/🍂️season/🔣️.json")]
validator = None if Draft202012Validator is None else Draft202012Validator(docs[2], registry=Registry().with_resources([(d["$id"], Resource.from_contents(d)) for d in docs if "$id" in d]))
if validator is None: print("jsonschema is not installed for this python: only the tissue, material and part rules are checked")
bad = 0
for asset_id, path in zip(sys.argv[1::2], sys.argv[2::2]):
    document = json.loads(Path(path).read_text())
    asset = json.loads((S / "🗂️catalog/🌳️vegetation" / asset_id / "🔣️.json").read_text()); asset = asset.get("asset", asset)
    issues = [] if validator is None else [f"schema /{'/'.join(map(str, e.path))} {e.message[:160]}" for e in list(validator.iter_errors(document))[:12]]
    season = document["season"]
    holds = lambda t, s: s["material"] in t["materials"] and ("ids" not in t or any(s["id"].startswith(p) for p in t["ids"]))
    tissues = {t["id"] for t in season["tissues"]}
    for scale, volume in asset["volumes"].items():
        body = volume.get("body", [])
        twice = [s["id"] for s in body if sum(holds(t, s) for t in season["tissues"]) > 1]
        if twice: issues.append(f"tissues overlap at 1:{scale}: {twice[:3]}")
        leaves = [s["id"] for s in body if "leaf" in s["material"] and not any(holds(t, s) for t in season["tissues"])]
        if leaves: issues.append(f"1:{scale}: {len(leaves)} leaf solids in no tissue, e.g. {leaves[:3]}")
    for t in season["tissues"]:
        if not any(holds(t, s) for v in asset["volumes"].values() for s in v.get("body", [])): issues.append(f"tissue {t['id']}: no solid")
    materials = {m["id"] for m in asset["materials"]} | {m["id"] for m in season["materials"]}
    parts = {p["id"] for p in season["parts"]}
    for stage in season["stages"]:
        for t in tissues - set(stage["tissues"]): issues.append(f"stage {stage['stage']}: tissue {t} not listed")
        for where, looks in (("tissue", stage["tissues"]), ("part", stage["parts"])):
            for key, look in looks.items():
                if key not in (tissues if where == "tissue" else parts): issues.append(f"stage {stage['stage']}: unknown {where} {key}")
                m = look.get("material"); 
                for x in ([] if m is None else [m] if isinstance(m, str) else m):
                    if x not in materials: issues.append(f"stage {stage['stage']} {key}: unknown material {x}")
    used = {m for s in season["stages"] for l in list(s["tissues"].values()) + list(s["parts"].values()) for m in ([l["material"]] if isinstance(l.get("material"), str) else l.get("material") or [])} | {s["material"] for p in season["parts"] for v in p["scales"].values() for s in v["body"]} | {w["material"] for k in season["weather"].values() for w in k["tissues"].values() if "material" in w}
    for m in season["materials"]:
        if m["id"] not in used: issues.append(f"material {m['id']} is never used")
        for style, table in season["swatches"].items():
            if m["id"] not in table: issues.append(f"swatches {style}: {m['id']} missing")
    for m in asset["materials"]:
        if m["id"] not in season["colours"]: issues.append(f"colours: {m['id']} missing")
    shown = {p for s in season["stages"] for p in s["parts"]} | {p for k in season["weather"].values() for p in k["parts"]}
    for p in parts - shown: issues.append(f"part {p}: never shown")
    print(asset_id, "ok" if not issues else "\n  " + "\n  ".join(issues)); bad += len(issues)
sys.exit(1 if bad else 0)
