"""🎫️ Independent model of what `repo fleet run --on any` does after two named workers refused: a refusal passes by itself when its sender states no reason, when the waiting lists name its predicate for its stage (`open` always), an absent worker is no candidate and a drained one says nothing about the others; the job waits when something passes and no worker refused after accepting for a permanent reason. Prints per case of 🔣️.json, in the order stage, predicate, stated, partner, whether it waits, and whether the closed predicate list covers the waiting lists."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
failure = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["SchedulingRefusal"]["properties"]
waiting = json.load(open(sys.argv[3], encoding="utf-8"))["policy"]["waiting"]


def judged(stage, predicate, stated):
    if not stated:
        return True, False
    momentary = predicate == "open" or predicate in waiting[stage]
    return momentary or predicate in ("absent", "drained"), not momentary and stage == "refused"


def waits(stage, predicate, stated, partner):
    mine = judged(stage, predicate, stated)
    rows = [mine, mine if partner == "alike" else (True, False)]
    return any(passes for passes, _ in rows) and not any(final for _, final in rows)


print(json.dumps({
    "closed": sorted(fixture["predicates"]) == sorted(failure["predicate"]["enum"]) and set(waiting["excluded"] + waiting["refused"]) <= set(fixture["predicates"]),
    "waits": [waits(stage, predicate, stated, partner) for stage in fixture["stages"] for predicate in fixture["predicates"] for stated in fixture["stated"] for partner in fixture["partners"]],
}))
