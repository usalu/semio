#!/usr/bin/env python3
"""🧮️ Independent oracle of the growth of the only running grant (standard library only): it is admitted when the growth fits the memory above the floor. usage: python3 -I 🐍️.py   prints one verdict per fixture case."""
import json
import os

FIXTURE = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧫️fixtures", "🔣️.json"), encoding="utf8"))
print(json.dumps([case["availableMegabytes"] - FIXTURE["floorMegabytes"] >= FIXTURE["growthMegabytes"] for case in FIXTURE["cases"]]))
