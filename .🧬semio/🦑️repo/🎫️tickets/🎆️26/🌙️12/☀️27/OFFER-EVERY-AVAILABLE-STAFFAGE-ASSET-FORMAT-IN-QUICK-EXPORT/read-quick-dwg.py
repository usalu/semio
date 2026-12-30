"""📐️ Uses the existing independent DWG oracle on the asset's quick download."""
import json
from pathlib import Path
import subprocess
import sys

reader = Path("🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️oracles/📐️dwg.py")
python, document = sys.argv[1:]
drawing = json.loads(subprocess.check_output([python, "-I", str(reader), document]))
assert drawing["version"] == "AC1024" and drawing["insunits"] == 6
assert drawing["totalEntities"] > 0
assert any(entity.get("points") for entity in drawing["entities"])
print(json.dumps({"version": drawing["version"], "units": drawing["units"], "entities": drawing["totalEntities"], "layers": list(drawing["layers"])}))
