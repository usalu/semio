"""🗒️ Summary of an asset for the pose lane: bones, poses, and per scale the drawn shapes (view, kind, role, bone) and the body solids (kind, bone, weights): shapes.py <asset json> [detail scale view]."""
import collections
import json
import sys

asset = json.load(open(sys.argv[1], encoding="utf-8"))["asset"]
print("dimensions", asset["dimensions"], "bones", len(asset["rig"]["bones"]), "poses", [(p["id"], p.get("key", False)) for p in asset["poses"]], "default", asset["presentation"]["defaultPose"])
for scale in ("500", "200", "100", "50"):
    volume, drawing = asset["volumes"][scale], asset["representations"][scale]
    if volume["status"] != "authored" or drawing["status"] != "authored":
        print(scale, volume["status"], drawing["status"])
        continue
    solids = collections.Counter((s["kind"], s.get("role"), "skinned" if "weights" in s else "rigid", "repeat" if "repeat" in s else "") for s in volume["body"])
    print(scale, "solids", len(volume["body"]), dict(solids), "solid bones", len({s["bone"] for s in volume["body"]}))
    for view in ("elevation", "front", "plan"):
        shapes = drawing["geometry"][view]
        print(" ", view, len(shapes), dict(collections.Counter((s["kind"], s.get("role")) for s in shapes)), "bones", len({s["bone"] for s in shapes}))
if len(sys.argv) > 3:
    for s in asset["representations"][sys.argv[2]]["geometry"][sys.argv[3]]:
        print({k: (v if len(str(v)) < 90 else str(v)[:90] + "…") for k, v in s.items()})
    for s in asset["volumes"][sys.argv[2]]["body"]:
        print({k: (v if len(str(v)) < 70 else str(v)[:70] + "…") for k, v in s.items()})
