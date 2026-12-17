import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️cancel.json").read_text()):
    assert row["lookup"] == int(row["stage"] == "lookup")
    assert row["download"] == int(row["stage"] == "download")
print("adoption cancellation oracle passed")
