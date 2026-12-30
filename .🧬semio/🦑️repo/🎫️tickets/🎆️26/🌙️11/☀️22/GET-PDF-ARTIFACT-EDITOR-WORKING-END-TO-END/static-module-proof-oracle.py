"""🧾 Compare the neutral factory path rewrite with Python's regex engine."""
import json
from pathlib import Path
import re

fixture = json.loads(Path(__file__).with_name("static-module-proof-vectors.json").read_text())
mapping = {record["raw"]: delivered for delivered, record in fixture["keys"].items()}
references = re.compile("|".join(map(re.escape, mapping)))
assert set(references.findall(fixture["raw"])) == set(mapping)
assert references.sub(lambda match: mapping[match[0]], fixture["raw"]) == fixture["served"]
assert references.sub(lambda match: mapping[match[0]], fixture["raw"]) != fixture["tampered"]
print("independent factory rewrite matched")
