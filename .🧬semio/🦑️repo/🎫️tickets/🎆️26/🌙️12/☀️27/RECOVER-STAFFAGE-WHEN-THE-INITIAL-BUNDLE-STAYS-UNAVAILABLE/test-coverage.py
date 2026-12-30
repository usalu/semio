"""🧪️ Reconcile Vitest's declared case list with verbose runs after a worker exits."""
import json
from pathlib import Path
import re
import sys

cases_path, *runs = map(Path, sys.argv[1:])
cases = {(Path(case["file"]).parent.name, case["name"]) for case in json.loads(cases_path.read_text())}
status = {}
for path in runs:
    for line in path.read_text().splitlines():
        text = re.sub(r"\x1b\[[0-9;]*m", "", line)
        match = re.match(r"^\s*([✓↓×])\s+\|[^|]*\| .*?/🧪️tests/([^/]+)/🟦️\.tsx > (.*?)(?: \d+ms)?$", text)
        if match:
            state, suite, name = match.groups()
            status[suite, name] = state

for case in sorted(cases - status.keys()):
    print(f"Pending: {case[0]} > {case[1]}")
for case in sorted(cases & status.keys()):
    if status[case] == "×":
        print(f"Failed: {case[0]} > {case[1]}")
print(f"{len(cases)} declared, {sum(status.get(case) == '✓' for case in cases)} passed, "
      f"{sum(status.get(case) == '↓' for case in cases)} skipped.")
assert cases <= status.keys() and all(status[case] in {"✓", "↓"} for case in cases)
