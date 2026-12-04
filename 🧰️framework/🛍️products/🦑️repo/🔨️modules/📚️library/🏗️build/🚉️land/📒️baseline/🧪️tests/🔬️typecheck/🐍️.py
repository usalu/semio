#!/usr/bin/env python3
"""🐍️ Independent model of the typecheck baseline rules (standard library only): reads `{"cases":[...],"normalize":[...]}` on stdin and prints the verdict of every error row and the normalized message of every normalize case."""
import json
import re
import sys


def normalize(message, roots):
    for root in roots:
        message = message.replace(root, "")
    message = re.sub(r"(\.(?:d\.ts|[cm]?[jt]sx?)):\d+(?::\d+)?", r"\1", message)
    return " ".join(message.split())


def key(file, code, message, roots):
    return file + "\n" + code + "\n" + normalize(message, roots)


def classify(case):
    left = {}
    for file, known in case["live"].items():
        if known is None:
            continue
        counts = {}
        for row in known:
            k = key(file, row["code"], row["message"], [])
            counts[k] = counts.get(k, 0) + 1
        left[file] = counts
    out = []
    for row in case["rows"]:
        file = row["file"]
        if file not in left:
            out.append("unknown")
        else:
            k = key(file, row["code"], row["message"], [])
            if left[file].get(k, 0) == 0:
                out.append("new")
            else:
                left[file][k] -= 1
                out.append("live-red")
    return out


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
    "normalize": [normalize(c["message"], c["roots"]) for c in document["normalize"]],
}, ensure_ascii=False))
