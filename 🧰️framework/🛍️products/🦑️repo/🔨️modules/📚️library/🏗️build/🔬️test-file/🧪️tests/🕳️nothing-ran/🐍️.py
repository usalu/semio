#!/usr/bin/env python3
"""🐍️ Independent oracle: reads the outputs line by line and names what is red, errors outside every test included."""
import json
import os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    FIXTURE = json.load(handle)
ROWS = FIXTURE["outputs"]


def about(asked, answered):
    ours, theirs = asked.split("/"), answered.split("/")
    case = theirs[-1][-8:] == ".feature" and theirs[:-1] == ours[:-1] and len(ours) > 2 and ours[-3] == "🧪️tests"
    return ours == theirs or case


def red(output):
    lines, names = output.split("\n"), set()
    passed = any(line.strip().endswith(" pass") and line.strip().split(" ")[0] not in ("0", "") for line in lines)
    for line in lines:
        if line.startswith("(fail) "):
            names.add(line[len("(fail) "):].rsplit(" [", 1)[0])
        if line == "# Unhandled error between tests":
            names.add("(an error outside every test)" if passed else "(the file does not load)")
    return sorted(names)


print(json.dumps({"red": [red(row["output"]) for row in ROWS], "about": [about(row["asked"], row["answered"]) for row in FIXTURE["answers"]]}))
