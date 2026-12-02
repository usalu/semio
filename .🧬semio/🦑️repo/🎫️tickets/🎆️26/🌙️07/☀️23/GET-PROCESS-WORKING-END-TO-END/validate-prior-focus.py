#!/usr/bin/env python3
"""🔏 Validate a completed focus report against its scenario and publication identities."""
import hashlib
import json
from pathlib import Path
import re
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"


def validate(tag, kind, process, robotic):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,79}", tag):
        raise ValueError("invalid prior tag")
    if kind == "historyedit":
        scenario = ticket / "process-actions-historyedit.json"
        expected = json.loads(scenario.read_text(encoding="utf-8"))
        steps = scenario.read_bytes().rstrip(b"\n")
    elif kind == "world":
        rows = json.loads((ticket / "process-actions-world.json").read_text(encoding="utf-8"))
        expected = rows[:3] + [row for row in rows[3:] if row["name"].startswith(("X0 ", "F", "H", "K", "D"))]
        steps = json.dumps(expected, ensure_ascii=False, indent=2).encode("utf-8")
    else:
        raise ValueError("unknown focus kind")
    if (generated / f"{tag}.done").read_text().strip() != "0":
        raise ValueError("prior focus did not finish successfully")
    data = (generated / f"{tag}-report.json").read_bytes()
    report = json.loads(data)
    run = report["run"]
    if run["tag"] != tag or run["passed"] is not True or run["expectedSteps"] != len(expected) or run["ranSteps"] != len(expected):
        raise ValueError("prior tag, result or step count differs")
    if run["scenarioSha256"] != hashlib.sha256(steps).hexdigest():
        raise ValueError("prior scenario digest differs")
    if kind == "historyedit" and run["scenario"] != "process-actions-historyedit.json":
        raise ValueError("prior archive scenario source differs")
    if kind == "world":
        source = (ticket / run["scenario"]).resolve()
        if not source.is_relative_to(generated.resolve()) or source.read_bytes().rstrip(b"\n") != steps:
            raise ValueError("prior world scenario source differs")
    if report["consoleErrors"] != [] or run["failures"] != []:
        raise ValueError("prior focus has console errors or failures")
    if [row["name"] for row in report["stepResults"]] != [row["name"] for row in expected]:
        raise ValueError("prior step results differ")
    for key, identity in (("hubReceipt", process), ("roboticReceipt", robotic)):
        receipt = run[key]
        if f"{receipt['wasmSha256']} {receipt['provenanceSha256']}" != identity:
            raise ValueError(f"prior {key} differs")
    return hashlib.sha256(data).hexdigest()


if __name__ == "__main__":
    try:
        print(validate(*sys.argv[1:]))
    except (OSError, ValueError, KeyError, TypeError, IndexError) as error:
        print(f"invalid prior focus: {error}", file=sys.stderr)
        sys.exit(1)
