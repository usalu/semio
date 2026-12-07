#!/usr/bin/env python3
"""🐍️ Independent reading of the load timeout rule, written from the documented rule and not from the TypeScript: a red is a load timeout when every failing test timed out, the live tree yields a definite verdict without the same failure, the host runs at least `minimum` runnable jobs per CPU and the second run against the same stage passed. Standard library only; reads `{minimum,verdicts,outputs}` on stdin and prints `{verdicts,timedOut}`."""
import json
import re
import sys


def verdict(case, minimum):
    names, timed = case["names"], set(case["timedOut"])
    if not names or any(name not in timed for name in names):
        return "failure"
    live = case["live"]
    if live["status"] == "unknown":
        return "failure"
    if live["status"] == "failed" and all(name in live["names"] for name in names):
        return "live-red"
    host = case["host"]
    if not (host["cpus"] > 0 and host["load"] >= minimum * host["cpus"]):
        return "quiet"
    return "load-timeout" if case["rerunPassed"] else "again"


def timed_out(output):
    lines = output.split("\n")
    found = set()
    for index, line in enumerate(lines[:-1]):
        stripped = line.strip()
        if stripped.startswith("(fail) ") and lines[index + 1].strip().startswith("^ this test timed out after "):
            found.add(re.sub(r" \[[0-9.]+m?s\]$", "", stripped[len("(fail) "):]).strip())
    return sorted(found)


document = json.load(sys.stdin)
print(json.dumps({
    "verdicts": [verdict(case, document["minimum"]) for case in document["verdicts"]],
    "timedOut": [timed_out(row["output"]) for row in document["outputs"]],
}, ensure_ascii=False))
