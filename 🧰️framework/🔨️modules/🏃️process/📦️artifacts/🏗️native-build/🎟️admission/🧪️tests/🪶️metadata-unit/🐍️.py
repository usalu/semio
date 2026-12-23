#!/usr/bin/env python3
"""🪶️ Independent oracle of the history key of a unit (standard library only): owner@crate|target|profile|types, where the types of a unit that emits no link output are the single word `metadata`. usage: python3 -I 🐍️.py   prints the keys of the fixture rows."""
import json
import os

FIXTURE = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf8"))
print(json.dumps(["{}@{}|{}|{}|{}".format(FIXTURE["package"], FIXTURE["crate"], row["target"], FIXTURE["profile"], ",".join(sorted(row["crateTypes"])) if row["emitsLink"] else "metadata") for row in FIXTURE["keys"]]))
