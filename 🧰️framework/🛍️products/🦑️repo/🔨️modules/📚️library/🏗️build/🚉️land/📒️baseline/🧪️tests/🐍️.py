#!/usr/bin/env python3
"""🐍️ Independent model of the baseline rules (standard library only): reads `{"cases":[...],"touched":[...]}` on stdin and prints, for every case, the verdict with the failing tests the stage caused and those that fail on the live tree too, and, for every touched row, whether the stage touches the test."""
import json
import sys


def classify(touched, names, live):
    names = sorted(set(names))
    if touched:
        return {"verdict": "touched", "stage": names, "preexisting": []}
    if live["status"] == "unknown":
        return {"verdict": "unknown", "stage": names, "preexisting": []}
    if live["status"] == "passed":
        return {"verdict": "stage-caused", "stage": names, "preexisting": []}
    known = set(live["names"])
    if not names:
        return {"verdict": "live-red" if not known else "stage-caused", "stage": [], "preexisting": []}
    stage = [n for n in names if n not in known]
    return {"verdict": "stage-caused" if stage else "live-red", "stage": stage, "preexisting": [n for n in names if n in known]}


def touches(file, paths):
    folder = file[: file.rindex("/") + 1] if "/" in file else ""
    return any(p == file or (folder != "" and p.startswith(folder)) for p in paths)


document = json.load(sys.stdin)
print(json.dumps({
    "cases": [classify(c["touched"], c["names"], c["live"]) for c in document["cases"]],
    "touched": [touches(t["file"], t["paths"]) for t in document["touched"]],
}, ensure_ascii=False))
