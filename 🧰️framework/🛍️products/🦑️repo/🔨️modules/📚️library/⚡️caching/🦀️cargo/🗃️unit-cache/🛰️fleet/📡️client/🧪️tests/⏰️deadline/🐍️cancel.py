import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️cancel.json").read_text()):
    assert row["aborted"]
    assert row["result"] == ("down" if row["operation"] == "getResult" else "undefined")
print("fleet lookup cancellation oracle passed")

late = json.loads(Path(__file__).with_name("🔣️late.json").read_text())
assert late["status"] == 200 and late["expectedResult"] is None and not late["markerExists"]
print("late response oracle passed")
