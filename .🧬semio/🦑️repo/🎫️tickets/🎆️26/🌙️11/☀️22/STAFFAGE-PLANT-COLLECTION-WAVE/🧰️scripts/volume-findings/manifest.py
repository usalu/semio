"""Updates one entry of the staffage manifest and the ticket's manifest row from a candidate row: `python3 manifest.py <generator folder> <id> [--write]` (keys heightM, widthM, distinction, title, poses, clips, symbols are taken from `🗑️generated/<folder>/<id>/row.json`)."""
import json
import sys
from pathlib import Path

K = Path(__file__).resolve().parents[2]
REPO = K.parents[6]
MANIFEST = REPO / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json"
folder, asset_id = sys.argv[1], sys.argv[2]
row = json.loads((K / "🗑️generated" / folder / asset_id / "row.json").read_text(encoding="utf-8"))
manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
entry = next(e for e in manifest["entries"] if e["id"] == asset_id)
changes = {k: (entry.get(k), row[k]) for k in ("heightM", "widthM", "distinction", "title", "poses", "clips", "symbols") if k in row and entry.get(k) != row[k]}
for key, (old, new) in changes.items():
    print(key, "|", str(old)[:70], "->", str(new)[:70])
if "--write" in sys.argv:
    for key, (_, new) in changes.items():
        entry[key] = new
    MANIFEST.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (K / "📥️manifest-rows" / f"{asset_id}.json").write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("written")
