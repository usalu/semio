"""📋️ Puts the manifest rows of `rows/*.json` into `🗂️catalog/🔣️.json`: one read-modify-write that touches only these rows.

Usage: `python3 manifest.py` (after `ball.py` and `net.py`); prints the rows written and verifies them by reading the manifest back.
"""
import glob
import json
import os

from common import CATALOG, atomic

HERE = os.path.dirname(os.path.abspath(__file__))
rows = {row["id"]: row for row in (json.load(open(path, encoding="utf-8")) for path in sorted(glob.glob(f"{HERE}/rows/*.json")))}
path = f"{CATALOG}/🔣️.json"
manifest = json.load(open(path, encoding="utf-8"))
entries = [rows.pop(entry["id"], entry) for entry in manifest["entries"]]
manifest["entries"] = entries + list(rows.values())
atomic(path, json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
back = {entry["id"] for entry in json.load(open(path, encoding="utf-8"))["entries"]}
print(len(back), [i for i in ("volleyball", "beach-volleyball", "volleyball-net-system") if i in back])
