"""🧾 Compare reset's publication namespace with Python UUID version and variant decoding."""
import json
from pathlib import Path
import re
import sys
import uuid
build = Path(sys.argv[1])
policy = json.loads((build / "🧬️schema/🗑️reset.json").read_bytes())
cases = json.loads((build / "🧪️tests/🧫️fixtures/🕸️graph/🔣️.json").read_bytes())["graphReset"]
def owned(name):
    for base in ("canonical.json", "authority.json"):
        if name == base: return True
        if not name.startswith(base + "."): continue
        token = name[len(base)+1:]
        try: value = uuid.UUID(token)
        except ValueError: continue
        return str(value) == token and value.version == 4 and value.variant == uuid.RFC_4122
    return False
def selected(name):
    return re.fullmatch(policy["$defs"]["OwnedName"]["pattern"],name) is not None
assert sorted(filter(owned,cases["files"])) == sorted(filter(selected,cases["files"])) == cases["removed"]
for version in "0123456789abcdef":
    for variant in "0123456789abcdef":
        name = f"canonical.json.80a93cdc-9545-{version}cc0-{variant}cd1-c3d294ad7042"
        assert owned(name) == selected(name)
print(len(cases["files"]), "declared files and 256 version/variant pairs match")
