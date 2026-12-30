#!/usr/bin/env python3
"""🐍️ Independent oracle of the repeated keys: the standard JSON reader of Python hands over every pair of an object, repeated ones too."""
import json
import os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    CASES = json.load(handle)["cases"]


def repeated(text):
    found = []

    def pairs(rows):
        seen = set()
        for key, _ in rows:
            if key in seen:
                found.append(key)
            seen.add(key)
        return dict(rows)

    try:
        json.loads(text, object_pairs_hook=pairs)
    except ValueError:
        return []
    return found


print(json.dumps([sorted(repeated(row["text"])) for row in CASES]))
