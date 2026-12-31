#!/usr/bin/env python3
"""🎯️ Independent look at the case: the two projects are not the same one, the stop passes its limit, and the authored declaration of the stopped project carries no inferred field, so a graph that holds it unchanged was never inferred."""
import json,pathlib
case=json.loads((pathlib.Path(__file__).parent/"🔣️.json").read_text(encoding="utf8"))
assert case["stopped"]!=case["stoppedOwner"] and case["takenMegabytes"]>case["limitMegabytes"]
assert "namedInputs" not in json.loads(case["files"][case["stopped"]+"/📋️project.json"])
print("foreign-owner-stop oracle: the case holds")
