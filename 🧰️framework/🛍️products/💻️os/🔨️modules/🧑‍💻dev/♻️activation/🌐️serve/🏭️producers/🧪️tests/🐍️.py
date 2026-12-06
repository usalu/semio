#!/usr/bin/env python3
"""Independent oracle of the producer roster of the OS Vite artifact inputs.

usage: 🐍️.py < selection.json > rows.json
It reads only the engine catalog and the produced-output producers and shares no code with the TypeScript implementation: engine directories are the first 24 hex digits of the SHA-256 of the exact source owner.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
UP = os.path.join(HERE, *[".."] * 5)
with open(os.path.join(HERE, "..", "..", "..", "..", "🏗️builder", "🌐️vite", "📥️artifacts", "🕸️engines", "📇️catalog.json"), encoding="utf-8") as handle:
    CATALOG = json.load(handle)
with open(os.path.join(UP, "🔌️plugin", "🌐️browser-bundle", "🏗️materialization", "🧾️produced-outputs", "🔣️.json"), encoding="utf-8") as handle:
    PRODUCERS = json.load(handle)["producers"]

selection = json.load(sys.stdin)
rows = []
if selection["engines"] != "none":
    for row in CATALOG["packages"]:
        if selection["engines"] == "renderer" and row["id"] == "puzzle":
            continue
        digest = hashlib.sha256(row["sourceOwner"].encode("utf-8")).hexdigest()[:24]
        rows.append({"path": "browser/%s/wasm-packages/%s" % (selection["mode"], digest), "target": row["packageName"] + ":wasm"})
rows.append({"path": "infinite/%s/fonts" % selection["mode"], "target": PRODUCERS["fonts"]})
json.dump(sorted(rows, key=lambda row: row["path"]), sys.stdout, ensure_ascii=False)
