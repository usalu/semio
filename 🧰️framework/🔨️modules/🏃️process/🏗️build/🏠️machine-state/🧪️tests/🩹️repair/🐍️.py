#!/usr/bin/env python3
"""🐍️ Second implementation of the decision whether a repair may move the content of a directory."""

import json
from pathlib import Path


def decide(facts, alive):
    """🧮️ Only content nobody holds moves."""
    if facts["entries"] == 0:
        return {"verdict": "empty"}
    if facts["locked"]:
        return {"verdict": "held", "reason": "repair-running"}
    if facts["openers"] is None:
        return {"verdict": "held", "reason": "cannot-tell"}
    claims = [("open-file", pid) for pid in facts["openers"]]
    claims += [("live-lease", pid) for pid in facts["tickets"] if pid in alive]
    claims += [("live-grant", pid) for pid in facts["records"] if pid in alive]
    return {"verdict": "held", "reason": claims[0][0], "pid": claims[0][1]} if claims else {"verdict": "move"}


def main():
    """🚀️ Checks every shared decision case."""
    cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))["decisions"]
    for case in cases:
        assert decide(case["facts"], set(case["alive"])) == case["expect"], case["id"]
    print(f"ok {len(cases)}")


if __name__ == "__main__":
    main()
