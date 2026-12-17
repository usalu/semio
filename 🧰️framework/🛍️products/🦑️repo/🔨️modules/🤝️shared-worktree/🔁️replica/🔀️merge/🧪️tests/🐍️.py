import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = os.path.join(HERE, "..", "🧬️schema", "🔣️.json")
MEMBERSHIP = os.path.join(HERE, "🧫️fixtures", "🧭️membership", "🔣️.json")


def reconcile(text, table, kept, excluded):
    lines = text.splitlines(keepends=True)
    inside, array, listed = False, None, {kept: [], excluded: []}
    for index, line in enumerate(lines):
        if array is None:
            if line.lstrip().startswith("["):
                inside = re.fullmatch(r"\[\s*" + re.escape(table) + r"\s*\]\s*(#.*)?", line.strip()) is not None
                continue
            opened = re.match(r"([A-Za-z0-9_.-]+)\s*=\s*\[\s*$", line)
            if opened:
                array = opened.group(1) if inside else ""
            continue
        if line.strip().startswith("]"):
            array = None
            continue
        entry = re.match(r'\s*"([^"]*)"\s*,?\s*(#.*)?$', line)
        if array in listed and entry:
            listed[array].append((index, entry.group(1)))
    names = {name for _, name in listed[excluded]}
    gone = {index for index, name in listed[kept] if name in names}
    return "".join(line for index, line in enumerate(lines) if index not in gone)


def main():
    with open(SCHEMA, encoding="utf-8") as handle:
        law = json.load(handle)["definitions"]["Membership"]["const"]
    with open(MEMBERSHIP, encoding="utf-8") as handle:
        fixture = json.load(handle)
    failures = []
    run = lambda text: reconcile(text, law["table"], law["kept"], law["excluded"])
    for row in fixture["reconciliations"]:
        if run(row["input"]) != row["output"]:
            failures.append(row["name"])
    for row in fixture["replays"]:
        if run(row["merged"]) != row["reconciled"]:
            failures.append(row["name"])
    for failure in failures:
        print("FAIL", failure)
    if not failures:
        print("ok", len(fixture["reconciliations"]) + len(fixture["replays"]))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
