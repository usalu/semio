"""🧾️ The reference rules of a season file without the engine: `python3 rules.py <asset>…` checks the catalog file of each plant: every tissue listed in every stage, every look, weather and swatch names things that exist, every part is shown, bones, regions and poses exist, ids are unique per scale, stages equal the calendar in id, order and title, and the end of a stage against the begin of the next (printed, not judged)."""
import json, sys
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
STYLES = ["aquarell", "futuristic", "goofy", "manga", "retro"]
for asset_id in sys.argv[1:]:
    asset = json.load(open(f"{S}/🌳️vegetation/{asset_id}/🔣️.json"))["asset"]
    season = json.load(open(f"{S}/🌳️vegetation/{asset_id}/🍂️season/🔣️.json"))["season"]
    calendar = json.load(open(f"{S}/🌳️vegetation/{asset_id}/🌱️habitat/🔣️.json"))["habitat"]["calendar"]
    bad = []
    materials = {m["id"] for m in asset["materials"]} | {m["id"] for m in season["materials"]}
    coloured = set(season["colours"]) | {m["id"] for m in season["materials"] if "colour" in m}
    bad += [f"material without colour: {m}" for m in sorted(materials - coloured)]
    tissues = [t["id"] for t in season["tissues"]]
    parts = {p["id"]: p for p in season["parts"]}
    bones = {b["id"] for b in asset["rig"]["bones"]}
    regions = {r["id"] for r in asset["thermal"]["regions"]}
    poses = {p["id"] for p in asset["poses"]}
    bad += [f"unknown pose {p}" for p in season["poses"] if p not in poses]
    if asset["presentation"]["defaultPose"] not in season["poses"]: bad.append("default pose missing")
    for t in season["tissues"]:
        bad += [f"tissue {t['id']}: unknown material {m}" for m in t["materials"] if m not in materials]
        bad += [f"tissue {t['id']}: unknown region {r}" for r in t.get("regions", []) if r not in regions]
    for scale in ["50", "100", "200", "500"]:
        body = asset["volumes"][scale].get("body", [])
        owner = {}
        for solid in body:
            mine = [t["id"] for t in season["tissues"] if solid["material"] in t["materials"] and ("ids" not in t or any(solid["id"].startswith(i) for i in t["ids"]))]
            if len(mine) > 1: bad.append(f"1:{scale} {solid['id']} in tissues {mine}")
        ids = [s["id"] for s in body] + [s["id"] for p in season["parts"] for s in p["scales"][scale]["body"]]
        if len(ids) != len(set(ids)): bad.append(f"1:{scale}: duplicate solid ids")
        for p in season["parts"]:
            for s in p["scales"][scale]["body"]:
                if s["bone"] not in bones: bad.append(f"1:{scale} {s['id']}: unknown bone {s['bone']}")
                if s["material"] not in materials: bad.append(f"1:{scale} {s['id']}: unknown material {s['material']}")
    for p in season["parts"]:
        if "region" in p and p["region"] not in regions: bad.append(f"part {p['id']}: unknown region {p['region']}")
    if [s["stage"] for s in season["stages"]] != [c["id"] for c in calendar]: bad.append("stages differ from the calendar")
    shown = set()
    def look(where, value):
        m = value.get("material")
        for name in ([m] if isinstance(m, str) else m or []):
            if name not in materials: bad.append(f"{where}: unknown material {name}")
    for stage, entry in zip(season["stages"], calendar):
        if stage["title"] != entry["title"]: bad.append(f"stage {stage['stage']}: title differs")
        bad += [f"stage {stage['stage']}: tissue {t} not listed" for t in tissues if t not in stage["tissues"]]
        for k, v in stage["tissues"].items():
            if k not in tissues: bad.append(f"stage {stage['stage']}: unknown tissue {k}")
            look(f"stage {stage['stage']} tissue {k}", v)
        for k, v in stage["parts"].items():
            if k not in parts: bad.append(f"stage {stage['stage']}: unknown part {k}")
            look(f"stage {stage['stage']} part {k}", v)
            shown.add(k)
    for kind, weather in season["weather"].items():
        for k, v in weather["tissues"].items():
            if k not in tissues: bad.append(f"weather {kind}: unknown tissue {k}")
            look(f"weather {kind} tissue {k}", v)
        for k in weather["parts"]:
            if k not in parts: bad.append(f"weather {kind}: unknown part {k}")
            shown.add(k)
    bad += [f"part {p}: never shown" for p in parts if p not in shown]
    for style in STYLES:
        swatches = json.load(open(f"{S}/🎭️styles/{style}/🔣️.json"))["style"]["swatches"]
        named = season["swatches"].get(style, {})
        bad += [f"swatches.{style}.{m}: {s}" for m, s in named.items() if s not in swatches or m not in materials]
        bad += [f"swatches.{style}: {m['id']} missing" for m in season["materials"] if m["id"] not in named]
    end = lambda c: c if isinstance(c, (int, float)) else c[1]
    begin = lambda c: c if isinstance(c, (int, float)) else c[0]
    jumps = []
    stages = season["stages"]
    for a, b in zip(stages, stages[1:] + stages[:1]):
        for group in ("tissues", "parts"):
            for k in set(a[group]) | set(b[group]):
                x, y = a[group].get(k, {"share": 0, "size": 1}), b[group].get(k, {"share": 0, "size": 1})
                d = abs(end(x["share"]) - begin(y["share"]))
                both = min(end(x["share"]), begin(y["share"])) > 0
                if d > 0.051 or (both and abs(end(x["size"]) - begin(y["size"])) > 0.051): jumps.append(f"{a['stage']}→{b['stage']} {k}: share {end(x['share'])}→{begin(y['share'])}, size {end(x['size'])}→{begin(y['size'])}")
    print(asset_id, "rules ok" if not bad else "", *bad[:20], sep="\n  " if bad else " ")
    print("  jumps between stages:", *(jumps or ["none"]), sep="\n    ")
