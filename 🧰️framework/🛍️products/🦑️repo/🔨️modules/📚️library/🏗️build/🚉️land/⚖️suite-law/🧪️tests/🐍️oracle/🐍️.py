"""⚖️ Independent Python reading of the suite law selection: no code of the TypeScript module is used, only the rule document and the entries.

Usage: python3 -I 🐍️.py <rule.json> <cases.json>   cases.json = list of entry lists; prints the reasons of each list.
"""
import json
import sys


def reasons(rule, entries):
    found = set()
    for entry in entries:
        path = "/" + entry["path"]
        if any(path.endswith(suffix) for suffix in rule["paths"]):
            found.add("table")
        if rule["testSegment"] in path and path.endswith(rule["testExtension"]):
            if entry["op"] == "delete":
                found.add("test-removed")
            elif entry["base"] is None:
                found.add("test-added")
            else:
                found.add("test-changed")
    return [reason for reason in ("table", "test-added", "test-removed", "test-changed") if reason in found]


if __name__ == "__main__":
    rule = json.load(open(sys.argv[1], encoding="utf-8"))
    print(json.dumps([reasons(rule, entries) for entries in json.load(open(sys.argv[2], encoding="utf-8"))]))
