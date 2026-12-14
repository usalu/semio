"""🦴 A draft of the frames file of a house for composing while the capacity queue is busy: only bones that are pure translations of the root (no angle, abduction or twist on the chain); the ruler carries the valid ranges only.
The real file comes from `frames.ts`, which overwrites the draft (rebuild the sheet and run the check once the real file exists). Run: `python3 h_frames_draft.py <slug> …`
"""
import json, os, sys
from board import CATALOG, GENERATED

for slug in sys.argv[1:]:
    asset = json.load(open(os.path.join(CATALOG, "🏠️houses", slug, "🔣️.json"), encoding="utf-8"))["asset"]
    rig = {bone["id"]: bone for bone in asset["rig"]["bones"]}
    bones = {}
    for id, bone in rig.items():
        o, chain, straight = [0.0, 0.0, 0.0], bone, True
        while chain:
            straight = straight and not any(chain.get(key) for key in ("angleDeg", "abductionDeg", "twistDeg"))
            o = [o[0] + chain.get("x", 0), o[1] + chain.get("y", 0), o[2] + chain.get("z", 0)]
            chain = rig.get(chain["parent"])
        if straight: bones[id] = {"affine": [1, 0, 0, 1, o[0], o[1]], "frame": {"o": o, "u": [1, 0, 0], "v": [0, 1, 0], "w": [0, 0, 1]}, "lengthM": bone["lengthM"], "parent": bone["parent"]}
    ruler = {scale: {"validRange": r["validRange"], "views": {}, "rest": None} for scale, r in asset["representations"].items() if r["status"] == "authored"}
    file = os.path.join(GENERATED, "frames", slug + ".json")
    if os.path.exists(file) and not json.load(open(file)).get("draft"):
        print(slug, "has real frames, kept"); continue
    json.dump({"asset": slug, "draft": True, "materials": [m["id"] for m in asset["materials"]], "defaultPose": asset["presentation"]["defaultPose"], "bones": bones, "ruler": ruler}, open(file, "w", encoding="utf-8"))
    print(slug, "draft bones:", ", ".join(bones), "| turned bones left out:", ", ".join(b for b in rig if b not in bones))
