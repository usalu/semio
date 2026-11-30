#!/usr/bin/env python3
"""H294: stages the unit limits of H99 (new files only) beside the capacity model. Usage: build-stage-b.py <stage dir>."""
import json, os, shutil, sys
H = os.path.dirname(os.path.abspath(__file__)) + "/../H99/stage/capacity"
CAP = "🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units"
out = sys.argv[1]
shutil.rmtree(out, ignore_errors=True); os.makedirs(out + "/base")
for root, _, names in os.walk(H):
    for n in names:
        s = os.path.join(root, n); d = out + "/tree/" + CAP + "/" + os.path.relpath(s, H + "/🧮️units")
        os.makedirs(os.path.dirname(d), exist_ok=True); shutil.copyfile(s, d)
json.dump({"version": 1, "id": os.path.basename(out), "lane": "H294", "title": "Unit limits: declared defaults and carving debt with en/de plan warnings", "bases": {}, "deletes": []}, open(out + "/stage.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
