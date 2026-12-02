import sys
sys.dont_write_bytecode = True
import importlib.util
import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests")
spec = importlib.util.spec_from_file_location("gbxml_oracle", root / "🌿️export-bim-1-gbxml/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
case = root / "🧫️fixtures/🌿️gbxml/🏠️house"
expected = json.loads((case / "🔬️measure/🔣️.json").read_text())
actual = json.loads(json.dumps(oracle.measure(oracle.Model((case / "gbxml.xml").read_bytes()))))

def differences(path, left, right):
    if isinstance(left, dict) and isinstance(right, dict):
        for key in sorted(left.keys() | right.keys()):
            if key not in left or key not in right:
                print(path + "/" + key, repr(left.get(key, "<missing>")), repr(right.get(key, "<missing>")))
            else:
                differences(path + "/" + key, left[key], right[key])
    elif left != right:
        print(path, repr(left), repr(right))

differences("", expected, actual)
