"""🦴️ What is drawn on a bone and what body it has: bone.py <id|file.json> <scales,…> <bone>… prints per scale the body solids of each bone (id, kind) and per view its drawn shapes (id, kind, the kind of its sweep, depth, filled or stroke), so a per-bone finding of the gate is read against the solids that can state the shape."""
import glob, json, sys
name, scales, bones = sys.argv[1], sys.argv[2].split(","), sys.argv[3:]
path = name if name.endswith(".json") else glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]
asset = json.load(open(path))["asset"]
for scale in scales:
    for bone in bones:
        print(f"1:{scale} {bone} solids", [(s["id"], s["kind"]) for s in asset["volumes"][scale]["body"] if s["bone"] == bone])
        for view in ("elevation", "front", "plan"):
            print(f"   {view}", [(s["id"], s["kind"] + ("/" + s["solid"]["kind"] if s.get("solid") else ""), s.get("z"), "filled" if s.get("filled") else "stroke") for s in asset["representations"][scale]["geometry"][view] if s["bone"] == bone])
