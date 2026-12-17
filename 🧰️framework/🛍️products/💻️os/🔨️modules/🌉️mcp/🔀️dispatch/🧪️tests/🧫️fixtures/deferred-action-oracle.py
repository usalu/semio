import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("deferred-action.json").read_text(encoding="utf-8"))
operation = json.dumps({"capabilityId": fixture["capability"], "input": fixture["input"]}, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
assert operation == fixture["expectedOp"]
print(operation)
