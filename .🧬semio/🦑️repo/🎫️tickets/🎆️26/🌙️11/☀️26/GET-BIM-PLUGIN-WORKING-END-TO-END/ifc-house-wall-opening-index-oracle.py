"""🔎 Check authored wall opening counts independently of the issued cursor."""
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
vectors = json.loads((ticket / "ifc-house-wall-opening-index-vectors.json").read_text())
source = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json").read_bytes()
assert hashlib.sha256(source).hexdigest() == vectors["source_sha256"]
model = json.loads(source)
assert len(model["openings"]) == vectors["opening_count"]
for case in vectors["cases"]:
    assert case["wall"] in model["walls"]
    assert sum(value["host"] == case["wall"] for value in model["openings"].values()) == case["count"]
print("Pinned House opening host cases passed")
