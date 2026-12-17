import hashlib
import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️.json").read_text()):
    actual = "unit-spool-" + hashlib.sha256((row["image"] + "\0" + row["root"]).encode()).hexdigest()[:32]
    assert actual == row["name"]
print("claim identity oracle passed")
