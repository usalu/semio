import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️cancel.json").read_text()):
    assert row["aborted"]
    assert row["result"] == ("down" if row["operation"] == "getResult" else "undefined")
print("fleet lookup cancellation oracle passed")

late = json.loads(Path(__file__).with_name("🔣️late.json").read_text())
assert late["status"] == 200 and late["expectedResult"] is None and not late["markerExists"]
print("late response oracle passed")

for row in json.loads(Path(__file__).with_name("🔣️http-bound.json").read_text()):
    headers_arrive = row["transport"] != "late-fault"
    reader_finishes = row["transport"] == "complete"
    cancelled = row["stop"] != "none"
    assert row["result"] == ("ok" if reader_finishes and not cancelled else None)
    assert row["cancelledBodies"] == int(headers_arrive and cancelled and not reader_finishes)
print("fleet HTTP completion and body ownership oracle passed")
