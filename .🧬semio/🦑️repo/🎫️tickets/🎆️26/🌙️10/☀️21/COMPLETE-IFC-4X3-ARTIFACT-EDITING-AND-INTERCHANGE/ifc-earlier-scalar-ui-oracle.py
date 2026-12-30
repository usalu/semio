import json
import re
from pathlib import Path

cases = json.loads(Path(__file__).with_name("ifc-earlier-scalar-ui-cases.json").read_text())
for case in cases:
    value = case["input"]
    if case["type"] == "IFCBOOLEAN":
        result = {"kind": "boolean", "value": value == "T"} if value in ("T", "F") else None
    elif len(value) <= 20 and re.fullmatch(r"(?:0|-?[1-9][0-9]*)", value):
        number = int(value)
        result = {"kind": "integer", "value": str(number)} if -(2**63) <= number < 2**63 else None
    else:
        result = None
    assert result == case["expect"], case
print(f"python integer oracle: {len(cases)} cases passed")
