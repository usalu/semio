#!/usr/bin/env python3
"""Independent model of the checkout frame of a unit: the declared root when it holds the package, else the nearest ancestor of the package with both checkout markers, else the retained cut (`<state>/c/<12 hex>`) that holds it, never for a package of the Cargo registry or a git checkout. Prints one JSON line per case with the computed root."""
import json, re, sys
doc = json.load(open(sys.argv[1]))
def holds(root, place):
    return place == root or place.startswith(root.rstrip("/") + "/")
def frame_root(case):
    declared, cwd, manifest, markers = case["declared"], case["cwd"], case["manifest"], set(case["markers"])
    place = manifest if manifest is not None and manifest.startswith("/") else cwd
    if not place.startswith("/") or re.search(r"(^|/)(registry/src|git/checkouts)/", place + "/"):
        return declared
    if declared is not None and declared.startswith("/") and holds(declared, place):
        return declared
    parts = place.rstrip("/").split("/")
    while True:
        candidate = "/".join(parts) or "/"
        if candidate in markers:
            return candidate
        if len(parts) <= 1:
            cut = re.match(r"^(.*?/c/[0-9a-f]{12})(?:/|$)", place)
            return cut.group(1) if cut else declared
        parts.pop()
for case in doc["cases"]:
    print(json.dumps({"label": case["label"], "root": frame_root(case)}, ensure_ascii=False))
