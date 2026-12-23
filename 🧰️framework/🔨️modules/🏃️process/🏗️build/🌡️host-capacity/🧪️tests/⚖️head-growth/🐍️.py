#!/usr/bin/env python3
"""⚖️ Independent oracle of the growth of a running grant beside a waiting head of the line (standard library only). Contract modelled: a running build gets the memory of its next unit before any waiting request, a prioritised one included; growth bookings are admitted in order while they fit the room left. usage: python3 -I 🐍️.py   prints, per fixture case, the ids of the admitted growths (head excluded), one list per wait of `waitedSeconds`."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def admitted(case):
    room, started = case["roomMegabytes"], []
    for growth in case["growths"]:
        if growth["megabytes"] <= room:
            started.append(growth["id"])
            room -= growth["megabytes"]
    return started


print(json.dumps([[admitted(case) for _ in FIXTURE["waitedSeconds"]] for case in FIXTURE["cases"]]))
