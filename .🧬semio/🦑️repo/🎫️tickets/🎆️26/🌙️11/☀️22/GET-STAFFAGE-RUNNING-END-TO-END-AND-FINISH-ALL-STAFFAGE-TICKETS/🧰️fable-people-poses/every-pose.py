"""📜 Lists the people that draw a `body` shape in `everyPose` of the silhouette fixture: `every-pose.py <fixture json> <category folder>` reads every asset of the category, appends the ids that are missing, takes out the people that draw none (the entries of other categories belong to other lanes and stay) and rewrites only that one line of the fixture."""
import json
import pathlib
import re
import sys

fixture, catalog = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
text = fixture.read_text(encoding="utf8")
listed = json.loads(text)["everyPose"]
drawing = []
for path in sorted(catalog.glob("*/🔣️.json")):
    asset = json.loads(path.read_text(encoding="utf8"))["asset"]
    if any(shape.get("kind") == "body" for rep in asset.get("representations", {}).values() for shapes in (rep.get("geometry") or {}).values() for shape in shapes):
        drawing.append(asset["id"])
people = {path.parent.name for path in catalog.glob("*/🔣️.json")}
kept = [x for x in listed if x not in people or x in drawing] + [x for x in drawing if x not in listed]
line = re.search(r'^(\s*"everyPose": )\[.*?\](,?)$', text, re.M | re.S)
fixture.write_text(text[: line.start()] + line.group(1) + json.dumps(kept, ensure_ascii=False) + line.group(2) + text[line.end() :], encoding="utf8")
print(f"everyPose: {len(listed)} -> {len(kept)}; added {[x for x in kept if x not in listed]}")
