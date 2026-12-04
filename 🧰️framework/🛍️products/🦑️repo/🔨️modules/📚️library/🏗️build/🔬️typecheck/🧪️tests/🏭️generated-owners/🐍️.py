#!/usr/bin/env python3
"""🐍️ Independent reading of the producers of generated inputs, written from the documented rule and not from the TypeScript: a relative import that lies under an output root of a generator contract is produced by that contract's target, a package specifier that a wasm package declaration lists is produced by the `wasm` target of the project that declares it, anything else has no producer. Standard library only; reads the fixture on stdin and prints one list of targets per case."""
import json
import posixpath
import sys

document = json.load(sys.stdin)
contracts = [
    (row["target"], [root["path"] for root in row["outputRoots"]])
    for row in document["taxonomy"]["generatorContracts"].values()
    if "target" in row and "outputRoots" in row
]
packages = {}
for entry in document["projects"]:
    project = entry["project"]
    for name, target in project.get("targets", {}).items():
        declared = target.get("metadata", {}).get("semio", {}).get("wasmPackageSourceV1")
        for output in (declared or {}).get("compileOutputs", []):
            packages[output["specifier"]] = project["name"] + ":" + name


def owners(case):
    specifier = case["specifier"]
    if specifier.startswith("."):
        path = posixpath.normpath(posixpath.join(posixpath.dirname(case["file"]), specifier))
        for target, roots in contracts:
            if any(path == root or path.startswith(root + "/") for root in roots):
                return [target]
        return []
    return [packages[specifier]] if specifier in packages else []


print(json.dumps([owners(case) for case in document["cases"]], ensure_ascii=False))
