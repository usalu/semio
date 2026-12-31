"""🧾 Independently reproduces the selected BIM model fingerprints from reviewed snapshots."""
import hashlib
import json
import math
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
columns = ("walls", "storeys", "openings", "slabs", "roofs", "columns", "beams", "curtain_walls", "stairs")
assets = {
    "house": ("🏡️house", "f691d7053edbeb71cf8d13d97c56104ed206119a4155740fec3cac7cbf90f624"),
    "office": ("🏢️office", "078636ae05a6b63ef33430d90d8ee5fbafd6df8474f8c089c5320c186972966a"),
    "empty": (None, None),
}
asset_root = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/"

def normalized(value):
    if isinstance(value, bool) or value is None or isinstance(value, str):
        return value
    if isinstance(value, (int, float)):
        return math.floor(value * 1_000_000 + .5)
    if isinstance(value, list):
        return [normalized(item) for item in value]
    return {key: normalized(item) for key, item in sorted(value.items())}

result = {}
with sqlite3.connect(":memory:") as db:
    for model, (asset, sha256) in assets.items():
        raw = (here / "🗑️generated" / "am" / "01" / "objects" / sha256).read_bytes() if sha256 else b'{"schema":"s.bim.model@1"}'
        assert not sha256 or hashlib.sha256(raw).hexdigest() == sha256
        document = json.loads(raw)
        fields = [name for name in columns if model != "empty" or name != "storeys"]
        keys = [[row[0] for row in db.execute("select key from json_each(?, ?) order by key", (raw.decode(), "$." + name))] for name in fields]
        walls = document.get("walls", {})
        layout = [[key, walls[key]["storey"], normalized(walls[key]["axis"])] for key in keys[0]]
        payload = [document["schema"], document.get("project", {}).get("name") if sha256 else None, keys, layout]
        digest = hashlib.sha256(json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
        result[model] = {"asset": asset_root + asset + "/📸️snapshot.json" if asset else None, "fingerprint": digest}
output = json.dumps(result, ensure_ascii=False, indent=2) + "\n"
if sys.argv[1:] == ["--write"]:
    with (here / "bim-speed-models.json").open("x", encoding="utf-8") as file:
        file.write(output)
else:
    assert json.loads(output) == json.loads((here / "bim-speed-models.json").read_text(encoding="utf-8"))
print("3 native speed fingerprints agree with SQLite and Python")
