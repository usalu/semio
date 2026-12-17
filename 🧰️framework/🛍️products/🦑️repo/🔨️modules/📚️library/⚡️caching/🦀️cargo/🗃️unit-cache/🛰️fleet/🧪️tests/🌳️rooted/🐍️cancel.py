import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️cancel.json").read_text()):
    stage = row["stage"]
    assert row["store"] == int(stage != "before")
    assert row["fetch"] == int(stage not in ("before", "store"))
    assert row["result"] == (stage == "none")
print("root hint cancellation oracle passed")
