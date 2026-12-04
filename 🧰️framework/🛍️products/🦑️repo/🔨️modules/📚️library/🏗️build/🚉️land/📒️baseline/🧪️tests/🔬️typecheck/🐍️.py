#!/usr/bin/env python3
"""🐍️ Independent model of the typecheck baseline rules (standard library only): reads `{"cases":[...],"normalize":[...]}` on stdin and prints the verdict of every error row, the anchor of every anchor case, the normalized message of every normalize case and the verdicts of every program case (the diagnostics of the compiler are given, the anchors are derived here from the sources)."""
import json
import re
import sys


def normalize(message, roots):
    for root in roots:
        message = message.replace(root, "")
    message = re.sub(r"(\.(?:d\.ts|[cm]?[jt]sx?)):\d+(?::\d+)?", r"\1", message)
    return " ".join(message.split())


def anchor(source, line):
    if source is None or line < 1:
        return None
    lines = re.split(r"\r\n|\r|\n", source)
    if line > len(lines):
        return None
    text = " ".join(lines[line - 1].split())
    return text[:400] if text else None


def key(file, code, anch, message, roots):
    tail = "~" + normalize(message, roots) if anch is None else "@" + anch
    return file + "\n" + code + "\n" + tail


def judge(live, rows):
    left = {}
    for file, known in live.items():
        if known is None:
            continue
        counts = {}
        for row in known:
            k = key(file, row["code"], row.get("anchor"), row["message"], [])
            counts[k] = counts.get(k, 0) + 1
        left[file] = counts
    out = []
    for row in rows:
        file = row["file"]
        if file not in left:
            out.append("unknown")
            continue
        k = key(file, row["code"], row.get("anchor"), row["message"], [])
        if left[file].get(k, 0) == 0:
            out.append("new")
        else:
            left[file][k] -= 1
            out.append("live-red")
    return out


def program(case):
    def anchored(files, diags):
        return [dict(d, anchor=anchor(files.get(d["file"]), d["line"])) for d in diags]
    live = {}
    for d in anchored(case["live"], case["liveDiagnostics"]):
        live.setdefault(d["file"], []).append(d)
    for file in case["live"]:
        live.setdefault(file, [])
    return judge(live, anchored(case["stage"], case["stageDiagnostics"]))


def classify(case):
    return judge(case["live"], case["rows"])


def measure(case):
    out, unkeyed = [], 0
    for row in case["files"]:
        if row["cached"]:
            continue
        if not row["keyed"]:
            if not row["exists"] or unkeyed >= case["limit"]:
                continue
            unkeyed += 1
        out.append(row["file"])
    return out


document = json.load(sys.stdin)
print(json.dumps({
    "cases": [classify(c) for c in document["cases"]],
    "measure": [measure(c) for c in document["measure"]],
    "anchor": [anchor(c["source"], c["line"]) for c in document["anchor"]],
    "programs": [program(c) for c in document["programs"]],
    "normalize": [normalize(c["message"], c["roots"]) for c in document["normalize"]],
}, ensure_ascii=False))
