#!/usr/bin/env python3
"""♻️ Independent reading of the reuse rules of the live baseline, written from the documented rules and not from the TypeScript: a stored verdict is reused when file and key are equal, it is not volatile and its scope equals the scope digest asked (a scoped file needs a digest, a plain file a row without scope); a failed verdict is volatile when no test is named, every named test timed out, or the failure is bound to the workspace; the scope digest is the SHA-256 of the sorted `path NUL sha256(content) LF` lines of the route tables, the declared extra inputs and the test sources found by walking the checkout without symlinks and without the skipped or hidden folders. Standard library only; reads `{fixture,directory}` on stdin and prints `{hits,volatile,digest}`."""
import hashlib
import json
import os
import sys


def hit(case):
    if case["key"] is None:
        return False
    for row in case["rows"]:
        if row["file"] != case["file"] or row["key"] != case["key"] or row.get("volatile"):
            continue
        if case["scoped"]:
            if case["digest"] is not None and row.get("scope") == case["digest"]:
                return True
        elif "scope" not in row:
            return True
    return False


def volatile(case):
    names, timed = case["names"], set(case["timedOut"])
    return len(names) == 0 or all(name in timed for name in names) or case["bound"]


def digest(directory, scope):
    suffixes = scope["rule"]["paths"] + scope["inputs"]
    lines = []
    for current, folders, files in os.walk(directory):
        folders[:] = [name for name in folders if name not in scope["skipped"] and not name.startswith(scope["prefix"]) and not os.path.islink(os.path.join(current, name))]
        for name in files:
            path = os.path.join(current, name)
            if os.path.islink(path):
                continue
            relative = os.path.relpath(path, directory).replace(os.sep, "/")
            slashed = "/" + relative
            if any(slashed.endswith(suffix) for suffix in suffixes) or (scope["rule"]["testSegment"] in slashed and slashed.endswith(scope["rule"]["testExtension"])):
                with open(path, "rb") as handle:
                    lines.append((relative, hashlib.sha256(handle.read()).hexdigest()))
    lines.sort()
    return hashlib.sha256("".join(f"{path}\0{content}\n" for path, content in lines).encode("utf-8")).hexdigest()


def main():
    data = json.load(sys.stdin)
    fixture = data["fixture"]
    print(json.dumps({
        "hits": [hit(case) for case in fixture["hits"]],
        "volatile": [volatile(case) for case in fixture["volatile"]],
        "digest": digest(data["directory"], fixture["scope"]),
    }))


main()
