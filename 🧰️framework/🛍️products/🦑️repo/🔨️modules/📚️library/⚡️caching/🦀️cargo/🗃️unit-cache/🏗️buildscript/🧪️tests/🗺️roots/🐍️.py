#!/usr/bin/env python3
"""Independent model of one build script run: prints one JSON line per text case with its stored text (output directory, lane, then each checkout root by its token, longest root first, only where a root ends at a path boundary) and one per binary case with whether the run is refused (the binary names the output directory, the lane or a directory of kind cwd or workspace)."""
import json, re, sys
doc = json.load(open(sys.argv[1]))
base = sys.argv[2]
tokens = doc["tokens"]
def fill(text):
    return text.replace("{B}", base)
def boundary(text, end):
    return end == len(text) or re.match(r"[A-Za-z0-9._-]", text[end]) is None
def neutral(case):
    text = fill(case["text"])
    text = text.replace(fill(case["outDir"]), tokens["out"])
    text = text.replace(fill(case["laneRoot"]), tokens["lane"])
    roots = sorted(({"kind": r["kind"], "path": fill(r["path"])} for r in case["roots"]), key=lambda r: -len(r["path"]))
    out, index = [], 0
    while index < len(text):
        hit = next((r for r in roots if text.startswith(r["path"], index) and boundary(text, index + len(r["path"]))), None)
        if hit is None:
            out.append(text[index]); index += 1
        else:
            out.append(tokens[hit["kind"]]); index += len(hit["path"])
    return "".join(out)
def refused(case):
    data = fill(case["binary"])
    named = [fill(case["outDir"]), fill(case["laneRoot"])] + [fill(r["path"]) for r in case["roots"] if r["kind"] in ("cwd", "workspace")]
    return any(path in data for path in named)
for case in doc["cases"]:
    print(json.dumps({"label": case["label"], "neutral": neutral(case)}, ensure_ascii=False))
for case in doc["binaries"]:
    print(json.dumps({"label": case["label"], "refused": refused(case)}, ensure_ascii=False))
