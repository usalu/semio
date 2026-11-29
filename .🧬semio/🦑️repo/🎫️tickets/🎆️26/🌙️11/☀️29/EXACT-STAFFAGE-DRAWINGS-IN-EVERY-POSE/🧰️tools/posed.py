"""🎭️ A copy of an asset document whose presentation pose is another pose, for the tools that look at the presentation pose only (`where.ts`, `at.ts` of the finishing lane): posed.py <file.json> <pose> <out.json>."""
import json
import sys

document = json.load(open(sys.argv[1], encoding="utf8"))
if sys.argv[2] not in [pose["id"] for pose in document["asset"]["poses"]]:
    raise SystemExit(f"no pose {sys.argv[2]}")
document["asset"]["presentation"]["defaultPose"] = sys.argv[2]
json.dump(document, open(sys.argv[3], "w", encoding="utf8"), ensure_ascii=False)
