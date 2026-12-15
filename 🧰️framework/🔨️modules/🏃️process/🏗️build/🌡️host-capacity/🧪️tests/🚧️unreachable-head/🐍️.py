#!/usr/bin/env python3
"""🚧️ Independent oracle of the head of the line that no host state can serve (standard library only). Contract modelled: the memory the host can give out even after every run of ours ended is the room above the floor plus what the running grant holds; a head whose need exceeds it is unreachable and yields its reservation once it has been unreachable for `yieldSeconds` (before that it keeps the line); a request behind a head that can be served is admitted only when it fits the room and still leaves the head its need (or after the head aged past the aging bound); behind a head that can never be served it is admitted when it fits the room. usage: python3 -I 🐍️.py   prints, per fixture case, the admitted ids for each wait of `waitedSeconds`."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def admitted(case):
    room = case["roomMegabytes"]
    reachable = room + (FIXTURE["holderReservedMegabytes"] if case["holder"] == "present" else 0)
    head = case["headMegabytes"]
    yields = case.get("unreachableSeconds") is not None and case["unreachableSeconds"] >= FIXTURE["yieldSeconds"]
    return [small["id"] for small in case["smalls"] if small["megabytes"] <= room and (small["megabytes"] + head <= room or (head > reachable and yields))]


print(json.dumps([[admitted(case) for _ in FIXTURE["waitedSeconds"]] for case in FIXTURE["cases"]]))
