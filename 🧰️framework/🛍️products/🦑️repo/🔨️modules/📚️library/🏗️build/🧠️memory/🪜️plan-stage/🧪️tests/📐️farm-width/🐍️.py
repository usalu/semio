#!/usr/bin/env python3
"""🐍️ Independent model of the width of the project farm and of the bounds of a farm process tree: `plain` is the number of whole workers of a worker budget that fit in the tree share of the host beside the resident plan (none limit on a serving host), `alone` the footprint a child that runs alone may reach, the declared maximum lowered to what the lean plan ceiling of the host leaves beside the parent, never below the child cap.

The width of the project farm (standard library only): the funds are counted once, what the granted host holds beyond the parent (never below zero: a parent above its grant already stands in the free memory of the sample) plus the free memory above the floor up to what the host has beyond the grant, less what other farms hold, and on a host whose process tree the slice guard judges (below serveHostMegabytes) never more than the guard allows: the share of the whole host less the parent and what other farms hold; one child at its cap, every further child at its typical footprint. `now` is the width the real sample funds, `capacity` the width asked of the host gate (the sample taken as if every other holder had left), null where the host serves the fleet and the plan has no limit."""
import json, math, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
policy = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["Policy"]["const"]
footprint = json.load(open(sys.argv[3], encoding="utf-8"))["definitions"]["Policy"]["const"]
child = policy["farmChildFootprintMegabytes"]["project-farm"]
ceiling = json.load(open(sys.argv[4], encoding="utf-8"))["definitions"]["Policy"]["const"]["ceilingBasisPoints"]
share = policy["treeShare"] * footprint["hardPercent"] / 100


def count(free):
    return 0 if free < child["capMegabytes"] else 1 + math.floor((free - child["capMegabytes"]) / child["typicalMegabytes"])


def width(case, available):
    host = case["host"]
    granted = host if "grant" not in case else min(host, math.floor(case["grant"] / policy["treeShare"]))
    farm = granted
    if granted < host and available is not None:
        farm = min(host, granted + math.floor(max(0, available - policy["availableFloorMegabytes"]) / policy["treeShare"]))
    if farm == host and host >= policy["serveHostMegabytes"]:
        return None
    parent = max(policy["parentFootprintMegabytes"], case.get("live", 0))
    funds = max(0, granted * share - parent) + (farm - granted) * share - case["others"]
    guard = host * share - parent - case["others"]
    return min(count(funds), count(guard) if host < policy["serveHostMegabytes"] else math.inf)




def plain(row):
    return None if row["host"] >= policy["serveHostMegabytes"] else max(0, math.floor((row["host"] * policy["treeShare"] - row["resident"]) / row["worker"]))


def alone(host):
    declared = child["aloneCapMegabytes"]
    return declared if host <= 0 else min(declared, max(child["capMegabytes"], math.floor(host * ceiling / 10000) - policy["parentFootprintMegabytes"]))


print(json.dumps({"cases": [{"now": width(case, case.get("available")), "capacity": width(case, case["host"])} for case in fixture["cases"]], "plain": [plain(row) for row in fixture["plain"]], "alone": [alone(host) for host in fixture["alone"]]}))
