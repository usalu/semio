#!/usr/bin/env python3
"""🐍️ Independent oracle of the Cargo preparation closure of a synthetic workspace corpus; it shares no code with `🟦️.ts`.
usage: 🐍️.py <corpus.json>     print, per case, the sorted package names the preparation of the case must reach."""
import json, sys


def corpus(document):
    root = document["root"]
    packages = {}
    for group in range(root["groups"]):
        for index in range(root["perGroup"]):
            name = f"lib-{group}-{index}"
            uses = [f"lib-{group}-{index - 1}"] if index % root["chain"] and index > 0 else []
            packages[name] = {"workspace": ".", "uses": uses}
    for row in document["nested"]["packages"]:
        packages[row["name"]] = {"workspace": document["nested"]["directory"], "uses": row["uses"]}
    return packages


def closure(packages, roots):
    seen, todo = set(), list(roots)
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        todo.extend(packages[name]["uses"])
    return sorted(seen)


def reached(document, case, packages):
    directory = case["manifest"].rsplit("/Cargo.toml", 1)[0] if "/" in case["manifest"] else "."
    if case["names"]:
        roots = case["names"]
    else:
        roots = [name for name, row in packages.items() if row["workspace"] == directory]
    return closure(packages, roots)


if __name__ == "__main__":
    document = json.load(open(sys.argv[1], encoding="utf8"))
    packages = corpus(document)
    print(json.dumps({case["id"]: reached(document, case, packages) for case in document["cases"]}, ensure_ascii=False))
