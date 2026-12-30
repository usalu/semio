"""🔢️ Read-only scan of every rendition and scale of the staffage catalogue for styled solids that have no pen: in the style registry (what the product's axonometric depiction dropped before the fix) and in the realistic representation (what a drawing without the styling, as the preview tool made it, dropped). Run: `python3 styled-solids-impact.py [report.json]`."""
import collections, json, pathlib, sys

CATALOG = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🎓️teaching/🏛️architecture/🧍️staffage").is_dir()) / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


styles = {p.parent.name: load(p)["style"] for p in CATALOG.glob("🎭️styles/*/🔣️.json")}
scanned = collections.Counter()
product, realistic, broken = [], [], []
for path in sorted(CATALOG.glob("*/*/🎭️styles/*/🔣️.json")):
    folder, style = path.parents[2], path.parent.name
    try:
        rendition = load(path)["rendition"]
        asset = load(folder / "🔣️.json")["asset"]
    except (ValueError, KeyError, OSError) as error:
        broken.append(f"{folder.name}/{style}: {error}")
        continue
    for scale, volume in rendition.get("volumes", {}).items():
        scanned[style] += 1
        own = styles[style]["pens"].get(scale, {})
        other = asset.get("representations", {}).get(scale, {}).get("pens")
        for hits, pens in ((product, own), (realistic, other)):
            dropped = [] if pens is None else [s for s in volume.get("body", []) if pens.get(s["role"]) is None]
            if dropped:
                hits.append({"asset": asset["id"], "style": style, "scale": int(scale), "solids": len(dropped), "of": len(volume["body"]), "roles": sorted({s["role"] for s in dropped})})
report = {"scanned": dict(scanned), "product": product, "realistic": realistic, "unreadable": broken}
if len(sys.argv) > 1:
    pathlib.Path(sys.argv[1]).write_text(json.dumps(report, ensure_ascii=False), encoding="utf-8")
print("scanned", sum(scanned.values()), dict(scanned), "unreadable", len(broken))
for name, hits in (("product (style pens)", product), ("realistic pens", realistic)):
    print(name, "rendition-scales", len(hits), "assets", len({h["asset"] for h in hits}), "solids", sum(h["solids"] for h in hits))
    for key in ("style", "scale"):
        print("  by", key, {k: (sum(h[key] == k for h in hits), sum(h["solids"] for h in hits if h[key] == k)) for k in sorted({h[key] for h in hits})})
