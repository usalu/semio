#!/usr/bin/env python3
"""🐍️ Independent model of the typecheck baseline rules (standard library only): reads `{"cases":[...],"normalize":[...],"declarations":[...]}` on stdin and prints the verdict of every error row, the normalized message of every normalize case and whether the declarations changed for every declarations case."""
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
        if file in case["touched"]:
            out.append("touched")
        elif file in case["affected"]:
            out.append("declarations")
        elif file not in left:
            out.append("unknown")
        else:
            k = key(file, row["code"], row["message"], [])
            if left[file].get(k, 0) == 0:
                out.append("new")
            else:
                left[file][k] -= 1
                out.append("live-red")
    return out


def signature(text):
    lines = []
    for line in text.split("\n"):
        if re.match(r"^export\b", line):
            lines.append(re.sub(r"\s*\{$", "", " ".join(line.split())).strip())
    return set(lines)


def changed(before, after):
    if before is None:
        return False
    if after is None:
        return True
    kept = signature(after)
    return any(line not in kept for line in signature(before))


document = json.load(sys.stdin)
print(json.dumps({
    "cases": [classify(c) for c in document["cases"]],
    "normalize": [normalize(c["message"], c["roots"]) for c in document["normalize"]],
    "declarations": [changed(c["before"], c["after"]) for c in document["declarations"]],
}, ensure_ascii=False))
