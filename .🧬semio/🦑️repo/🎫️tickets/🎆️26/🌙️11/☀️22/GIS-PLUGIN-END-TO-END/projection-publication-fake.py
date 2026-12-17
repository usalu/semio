import json
import sys
from pathlib import Path

rows = json.loads(Path(sys.argv[1]).read_text())["cases"]
for row in rows:
    retained = ["original"]
    called = False
    if row["operation"] == 17 and row["session"] == "owner" and row["receipt"] == "owner" and row["frontier"] == "current" and row["funded"]:
        retained.pop()
        called = True
    assert called == row["called"] and bool(retained) == row["inputRetained"], row["name"]
print(f"Validated {len(rows)} publication fake cases")
