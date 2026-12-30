import json
import ntpath
from pathlib import Path

path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏷️natural-file-save-name/🧫️fixtures/🔣️.json")
cases = json.loads(path.read_text(encoding="utf-8"))["cases"]
for case in cases:
    name = case["expected"]
    assert ntpath.basename(name) == name and not ntpath.isreserved(name), (case["id"], name)
    assert len(name.encode("utf-8")) <= 255, (case["id"], name)
print(f"{len(cases)} portable expected names")
