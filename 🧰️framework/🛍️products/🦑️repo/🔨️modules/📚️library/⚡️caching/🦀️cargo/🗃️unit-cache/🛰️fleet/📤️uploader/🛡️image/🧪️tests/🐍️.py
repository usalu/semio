import json
from pathlib import Path
rows = json.loads(Path(__file__).with_name("🔣️.json").read_text())
for row in rows:
    a, b = row["a"], row["b"]
    actual = a["initialState"] == b["initialState"] == "mounted" and all(a[k] == b[k] for k in ("receiptSha256", "directory", "backing", "root"))
    assert actual == row["expected"]
print("image identity oracle passed")
