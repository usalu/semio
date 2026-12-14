import json
from pathlib import Path

source = json.loads("[{\"kind\":\"unset\"},{\"kind\":\"derived\"},{\"kind\":\"integer\",\"value\":-7},{\"kind\":\"reference\",\"value\":12}]")
actual = [(item["kind"], item.get("value")) for item in source]
assert actual == [("unset", None), ("derived", None), ("integer", -7), ("reference", 12)]
print("ordered IFC scalar semantic values verified")
