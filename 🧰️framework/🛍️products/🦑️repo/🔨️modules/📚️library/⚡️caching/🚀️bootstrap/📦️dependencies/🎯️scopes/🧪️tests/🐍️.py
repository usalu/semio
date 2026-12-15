"""🐍️ Recomputes every verdict of the language-agnostic scope and restart fixture with plain Python, independent of the TypeScript implementation.

Usage: python3 -I 🐍️.py <fixture.json>   prints one JSON document of verdicts keyed like the fixture.
"""
import json
import re
import sys


def byte_order(values):
    return sorted(values, key=lambda value: value.encode("utf-8"))


def ownership(selection):
    if selection["kind"] == "all":
        return {"kind": "all"}
    owners = [selection["owner"]] if selection["kind"] == "scope" else selection["owners"]
    return {"kind": "closure", "roots": byte_order({owner for owner in owners if owner != "."})}


def ensure(declared):
    if not declared:
        return {"kind": "all"}
    owners = byte_order({".", *declared})
    return {"kind": "scope", "owner": owners[0]} if len(owners) == 1 else {"kind": "scopes", "owners": owners}


def change_key(message):
    start = message.find(": ")
    if start < 0:
        return None
    rest = message[start + 2:]
    end = rest.find(";")
    key = (rest if end < 0 else rest[:end]).strip()
    return key or None


def retry(row, policy):
    maximum = max(policy["maximumAttempts"], policy.get("maximumProgressAttempts", policy["maximumAttempts"])) if row.get("progress") else policy["maximumAttempts"]
    if row["aborted"] or row["unresolved"] or row["attempt"] + 1 >= maximum:
        return False
    lower = row["message"].lower()
    if any(word in lower for word in policy["excluded"]):
        return False
    return any(re.search(pattern, row["message"]) for pattern in policy["patterns"])


def main():
    data = json.load(open(sys.argv[1], encoding="utf-8"))
    out = {
        "ownership": {row["id"]: ownership(row["selection"]) for row in data["ownership"]},
        "ensure": {row["id"]: ensure(row["declared"]) for row in data["ensure"]},
        "changeKey": {row["id"]: change_key(row["message"]) for row in data["changeKey"]},
        "retry": {row["id"]: retry(row, data["retryPolicy"]) for row in data["retry"]},
    }
    print(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    main()
