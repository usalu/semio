"""🛩️ Check the authored whole-plane to whole-capsule morph contract."""

import json
from pathlib import Path

path = Path("🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🫗️casting/🔀️transitions/🔣️.json")
document = json.loads(path.read_text())
matches = [item for item in document["transitions"] if item["id"] == "grasshopper.casting.wrong-way.plane-to-red"]
assert len(matches) == 1
transition = matches[0]
assert transition["source"]["entity"] == "grasshopper.casting.wrong-way.world-plane"
assert transition["target"]["entity"] == "grasshopper.casting.wrong-way.red-plane"
assert transition["relation"] == "one-to-one"
assert transition["recipe"] == "hull"
assert transition["correspondence"] == {"kind": "identity"}
assert transition["timing"]["duration"] == 1.4 and transition["copy"] is False
print("Casting uses the full silhouette morph between both whole endpoints")
