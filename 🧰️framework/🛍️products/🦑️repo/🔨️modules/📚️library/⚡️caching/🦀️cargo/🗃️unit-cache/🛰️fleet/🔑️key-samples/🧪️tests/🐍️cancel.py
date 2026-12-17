import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("cancellation.json").read_text()):
    stage = row["stage"]
    assert row["head"] == int(stage != "before")
    assert row["store"] == int(stage not in ("before", "head"))
    assert row["reference"] == (stage == "none")
print("sample cancellation oracle passed")
