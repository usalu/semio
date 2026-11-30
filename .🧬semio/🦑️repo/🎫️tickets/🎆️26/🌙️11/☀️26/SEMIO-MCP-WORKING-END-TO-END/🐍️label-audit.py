import json
import os
import sys

ROOT = "/Users/ueli/Documents/semio"
TICKET = os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END")
OUT = os.path.join(TICKET, "🗑️generated/label-audit.txt")
PRUNE = {"node_modules", ".git", "target", "units", "🗑️generated", ".build"}
DESCRIPTOR = "\U0001F523"


def is_descriptor(name):
    return name.startswith(DESCRIPTOR) and name.endswith(".json")


def in_scope(rel, name):
    return rel.split(os.sep)[0] == "🌎️hub" or rel.endswith(os.path.join("🧩️component"))


def find_labels(node, path, found):
    if isinstance(node, dict):
        for key, value in node.items():
            here = path + [key]
            if key == "label":
                if isinstance(value, str):
                    found.append(("string", "/".join(here)))
                elif isinstance(value, dict):
                    found.append(("matrix", "/".join(here)))
                else:
                    found.append(("other", "/".join(here)))
            find_labels(value, here, found)
    elif isinstance(node, list):
        for index, value in enumerate(node):
            find_labels(value, path + [str(index)], found)


def classify(found):
    kinds = {kind for kind, _ in found}
    if not kinds:
        return "no-label"
    if kinds == {"matrix"}:
        return "matrix"
    if kinds == {"string"}:
        return "plain"
    return "mixed"


def main():
    rows = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in PRUNE]
        for name in filenames:
            if not is_descriptor(name):
                continue
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, ROOT)
            if not (rel.split(os.sep)[0] == "🌎️hub" or full.endswith(os.path.join("🧩️component", name))):
                continue
            try:
                with open(full, encoding="utf-8") as handle:
                    data = json.load(handle)
            except (OSError, ValueError) as error:
                rows.append(("error", rel, [], str(error)))
                continue
            found = []
            find_labels(data.get("manifest", data), ["manifest"], found)
            rows.append((classify(found), rel, found, ""))
    rows.sort(key=lambda row: (row[0], row[1]))
    counts = {}
    for status, rel, found, error in rows:
        counts[status] = counts.get(status, 0) + 1
    lines = ["# label audit: " + str(len(rows)) + " descriptors", ""]
    for status in sorted(counts):
        lines.append(f"{status}: {counts[status]}")
    lines.append("")
    for status in ["plain", "mixed", "matrix", "no-label", "error"]:
        selected = [row for row in rows if row[0] == status]
        if not selected:
            continue
        lines.append(f"## {status} ({len(selected)})")
        for _, rel, found, error in selected:
            detail = error if error else ", ".join(f"{kind}@{where}" for kind, where in found[:6])
            lines.append(f"{rel}  [{detail}]")
        lines.append("")
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")
    print("\n".join(lines[:8]))
    print("written:", OUT)


if __name__ == "__main__":
    sys.exit(main())
