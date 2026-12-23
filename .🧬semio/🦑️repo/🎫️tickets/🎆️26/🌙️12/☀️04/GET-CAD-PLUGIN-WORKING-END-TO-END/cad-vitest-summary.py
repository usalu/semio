#!/usr/bin/env python3
"""🧾️ Prints each failing test of a vitest json report once, grouped by first message line, with its first source frame."""
import collections, json, re, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
groups = collections.OrderedDict()
counts = collections.Counter()
for suite in report["testResults"]:
    if suite.get("message"):
        print("SUITE", suite["message"][:400])
    for case in suite["assertionResults"]:
        counts[case["status"]] += 1
        if case["status"] != "failed":
            continue
        lines = case["failureMessages"][0].split("\n")
        frames = [l.strip() for l in lines if re.search(r"\.tsx?:\d+:\d+", l) and "node_modules" not in l]
        short = " <- ".join(re.sub(r".*(/[^/]+/[^/]+:\d+):\d+\)?$", r"\1", f) for f in frames[: int(sys.argv[2]) if len(sys.argv) > 2 else 2])
        groups.setdefault((lines[0][:170], short), []).append(" > ".join(case["ancestorTitles"][-1:] + [case["title"]]))
print(dict(counts))
for (message, frame), names in groups.items():
    print(f"[{len(names)}] {message}\n     at {frame}\n     e.g. {names[0][:150]}")
