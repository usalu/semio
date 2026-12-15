"""Independent oracle (standard library only) of the nested lease: reads cases from stdin, each a list of grants (id, reserved, lent) with the ids of the enclosing ones, the need of the nested request and the lease share in basis points; prints for each case the pair [ancestor, megabytes] of the ancestor with the most free memory (its reservation times the share, less the leases it already lent), or null when none covers the need."""
import json
import sys


def lease(case):
    rooms = []
    for gid in case["ancestors"]:
        g = next(x for x in case["grants"] if x["id"] == gid)
        if g.get("lent"):
            continue
        free = g["reserved"] * case["share"] // 10000 - sum(x["reserved"] for x in case.get("leases", []) if x["nestedIn"] == gid)
        rooms.append((-free, gid, free))
    if not rooms:
        return None
    rooms.sort()
    free, gid = rooms[0][2], rooms[0][1]
    if free < case["need"]:
        return None
    return [gid, min(free, max(case["need"], case["need"]))]


print(json.dumps([lease(c) for c in json.load(sys.stdin)]))
