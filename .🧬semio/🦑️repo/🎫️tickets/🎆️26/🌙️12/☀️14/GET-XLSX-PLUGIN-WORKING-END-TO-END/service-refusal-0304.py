import json
import re
import sys
from pathlib import Path
from jsonschema import Draft202012Validator

fixture = json.loads(Path(sys.argv[1]).read_text())
source = Path(sys.argv[2]).read_text()
store = Path(sys.argv[3]).read_text()
runtime = set(re.findall(r'throw new Error\("([^"]+)"\)', source + store))
operator_refusals = [
    "installed-service.unavailable",
    "installed-service.foreign-owner",
    "inference.capacity",
    "inference-proposal: exact document owner required",
    "inference-proposal: authenticated authority required",
]
assert set(operator_refusals) <= runtime
contract = Draft202012Validator({"type": "string", "enum": operator_refusals})
for message, _, expected in fixture:
    assert contract.is_valid(message) == (expected is not None), message
print(f"{len(fixture)} fixture rows match the runtime refusal contract")
