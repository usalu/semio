#!/usr/bin/env python3
"""⚖️ Independent oracle of the growth of a running grant behind an aged head of the line (standard library only). Contract modelled: a growth booking of a running grant is admitted when it fits the room; behind an aged head that the room cannot carry it is admitted only when the grant it belongs to started before the head arrived (the head waits for that grant to end, never for its growth to be refused) or when it still fits beside the head (its size plus the head fits the room); the head itself starts only when it fits. usage: python3 -I 🐍️.py   prints, per fixture case, the ids of the admitted growths (head excluded), one list per wait of `waitedSeconds`."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def admitted(case):
    room, head = case["roomMegabytes"], FIXTURE["headMegabytes"]
    head_fits = head <= room
    started = []
    for growth in case["growths"]:
        size = growth["megabytes"]
        if size > room:
            continue
        if head_fits or (case["holder"] == "older" and not case.get("headMarkedTop")) or size + head <= room and not case.get("headMarkedTop"):
            started.append(growth["id"])
    return started


print(json.dumps([[admitted(case) for _ in FIXTURE["waitedSeconds"]] for case in FIXTURE["cases"]]))
