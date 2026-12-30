"""🐍️ Judges the probe outcome cases with the standard library, against the same cases as the native probes."""
import json
import re
import subprocess
import sys
from pathlib import Path

here = Path(__file__).parent
cases = json.loads((here / "native-outcomes.json").read_text(encoding="utf-8"))
table = json.loads((here / "../../🔣️.json").read_text(encoding="utf-8"))
patterns = {row["id"]: row["probe"]["pattern"] for row in table["tools"]}


def judge(row, hook):
    if row["script"] is None:
        return "missing", None
    limit = cases["timeoutLimitMilliseconds" if row.get("timeout") else "limitMilliseconds"] / 1000
    try:
        run = subprocess.run(["/bin/sh", "-c", row["script"]], capture_output=True, text=True, timeout=limit)
    except subprocess.TimeoutExpired:
        return "failed", None
    if hook:
        return ("ok", row["pin"]) if run.returncode == 0 else ("missing", None)
    if run.returncode != 0:
        return "failed", None
    match = re.search(patterns[row["id"]], run.stdout + run.stderr, re.MULTILINE)
    if match is None:
        return "failed", None
    found = match.group(1)
    return "ok" if found == row["pin"] or found.startswith(row["pin"] + ".") else "differs", found


wrong = [
    f'{row["name"]}: {judge(row, group == "hooks")}'
    for group in ("versions", "hooks")
    for row in cases[group]
    if judge(row, group == "hooks") != (row["status"], row["found"])
]
print("\n".join(wrong) or f'{len(cases["versions"]) + len(cases["hooks"])} outcome cases agree')
sys.exit(1 if wrong else 0)
