from pathlib import Path
import json
t = Path(__file__).parent
g = t / "🗑️generated"
catalog = Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
load = lambda p: json.loads(p.read_text(encoding="utf-8"))
cells = {}
for line in (g / "current.log").read_text().splitlines():
    key, violations, *scores = line.split()
    assert violations == "0", line
    cells[key + "/realistic"] = scores[:3]
for line in (g / "final-styles.log").read_text().splitlines():
    key, *scores = line.split()
    cells[key] = scores
assert len(cells) == 504
worst = min((float(score),key,view) for key,scores in cells.items() for score,view in zip(scores,("elevation","front","plan")))
assert worst[0] >= .95, worst
lines = ["# Drawing and volume verification", "", "The 77 existing assets with missing drawings account for 84 scale entries across six styles. All 504 drawings have geometry in elevation, front and plan and a matching 3D body. The 84 realistic drawings pass the office-laser profile.", "", f"Each score measures intersection over union in the default pose. The lowest of 1,512 view comparisons was {worst[0]:.5f} for `{worst[1]}` in {worst[2]}. Styled measurements use the rendition geometry and body, excluding ground strokes. Counts are drawing shapes in elevation, front and plan, followed by body solids before instancing.", "", "| Asset | Scale | Style | Shapes | Solids | Elevation | Front | Plan |","|---|---|---|---|---:|---:|---:|---:|"]
for batch in load(t / "🗂️batches.json").values():
    for item in batch:
        asset = item["slug"]
        folder = catalog / item["cat"] / asset
        for style in ["realistic","goofy","aquarell","manga","futuristic","retro"]:
            model = load(folder / "🔣️.json")["asset"] if style == "realistic" else load(folder / "🎭️styles" / style / "🔣️.json")["rendition"]
            for k in item["missing"]:
                scores=cells[f"{asset}/{k}/{style}"]
                geom=model["representations"][k]["geometry"]
                shapes="/".join(str(len(geom[v])) for v in ("elevation","front","plan"))
                solids=len(model["volumes"][k]["body"])
                assert solids and len(scores)==3
                lines.append("| "+" | ".join([asset,"1:"+k,style,shapes,str(solids),*scores])+" |")
(t/"matrix.md").write_text("\n".join(lines)+"\n",encoding="utf-8")

