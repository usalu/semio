#!/usr/bin/env python3
"""Independent model of the neutral text of a stored unit: replaces each root directory by its token wherever the root ends at a path boundary, the longest root first, and prints one JSON line per case with the computed text."""
import json, re, sys
doc = json.load(open(sys.argv[1]))
tokens = doc["tokens"]
def neutral(roots, text):
    ordered = sorted(roots, key=lambda row: -len(row["path"]))
    out, index = [], 0
    while index < len(text):
        hit = None
        for row in ordered:
            path = row["path"]
            if text.startswith(path, index):
                end = index + len(path)
                if end == len(text) or not re.match(r"[A-Za-z0-9._-]", text[end]):
                    hit = row
                    break
        if hit is None:
            out.append(text[index])
            index += 1
        else:
            out.append(tokens[hit["kind"]])
            index += len(hit["path"])
    return "".join(out)
for case in doc["cases"]:
    print(json.dumps({"label": case["label"], "neutral": neutral(case["roots"], case["text"])}, ensure_ascii=False))
