#!/usr/bin/env python3
"""Independent oracle of the reclaim decision of an unowned directory, written from the table in words and not from the TypeScript.
Usage: 🐍️.py gen N SEED > cases.json   (random identity facts with the expected decision)"""
import json, random, sys

DAY = 86400000


def decide(c):
    if c["owned"]:
        return ("keep", "owned")
    if c["link"]:
        return ("keep", "link")
    if not c["complete"]:
        return ("keep", "unmeasured")
    if c["idleMs"] < c["quietMs"]:
        return ("keep", "quiet")
    if c["idleMs"] < c["reclaimAfterMs"]:
        return ("keep", "young")
    if c["holders"] is None:
        return ("keep", "holders-unknown")
    if len(c["holders"]) > 0:
        return ("keep", "held")
    if c["leased"] is None:
        return ("keep", "lease-unknown")
    if c["leased"]:
        return ("keep", "leased")
    if c["attached"] is None:
        return ("keep", "attached-unknown")
    if c["attached"]:
        return ("keep", "attached")
    return ("reclaim", "reclaim")


def gen(n, seed):
    rnd = random.Random(seed)
    out = []
    for _ in range(n):
        c = {
            "owned": rnd.random() < 0.1,
            "link": rnd.random() < 0.1,
            "complete": rnd.random() < 0.9,
            "quietMs": rnd.choice([0, 3600000]),
            "reclaimAfterMs": rnd.choice([7 * DAY, 14 * DAY, 3600000]),
            "holders": rnd.choice([[], [], [], [4242], [11, 12], None]),
            "leased": rnd.choice([False, False, False, True, None]),
            "attached": rnd.choice([False, False, False, True, None]),
        }
        c["idleMs"] = rnd.choice([0, 1000, 3599999, 3600000, 6 * DAY, 7 * DAY - 1, 7 * DAY, 30 * DAY, c["reclaimAfterMs"], c["quietMs"]])
        action, reason = decide(c)
        c["expected"] = {"action": action, "reason": reason}
        out.append(c)
    return out


if sys.argv[1] == "gen":
    print(json.dumps(gen(int(sys.argv[2]), int(sys.argv[3]))))
