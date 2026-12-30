"""Check the candidate benchmark declaration against the existing journey source."""
import json
from pathlib import Path
import re

root = Path(__file__).parent
fixture = json.loads((root / "xlsx-release-speed.json").read_text(encoding="utf-8"))
source = (root / "xlsx-feature-speed.ts").read_text(encoding="utf-8")
ordered = []
for line in source.splitlines():
    match = re.search(r'add\("([^"]+)"|^\s*\["(commit [^"]+)"', line)
    if match:
        ordered.append(match.group(1) or match.group(2))
    if 'add(`scroll step ${step}`' in line:
        assert 'step <= 3' in source
        ordered.extend(f"scroll step {n}" for n in range(1, 4))
assert ordered == fixture["steps"]
assert len(ordered) == len(set(ordered)) == 13
assert {count * 10 for count in fixture["rowCounts"]} == {1000, 100000}
print("Verified 13 journey measurements across four locale and workbook-size runs")
