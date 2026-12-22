import json
from pathlib import Path

rows = json.loads(Path(__file__).with_name("receipt-shape.json").read_text())
for row in rows:
    expected = set(row["expected"]) | {"🧾️receipt.json"}
    assert [path for path in row["actual"] if path not in expected] == row["unexpected"]
