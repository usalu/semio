"""Independent oracle of the elastic sizing laws: python3 -I oracle.py < policy.json > oracle.json (the `products` rule, platform darwin, cap 2^35)."""
import json
import math
import sys

CAP = 34359738368
MIB = 1048576


def ceiling(rule, free, allocated):
    total = free + allocated
    kept = max(rule["growHostFreeFloorBytes"], total * rule["growHostFreeFloorPercent"] // 100)
    return min(rule["maximumBytes"], CAP, max(0, total - kept))


def growth(rule, capacity, free, allocated):
    align = rule["alignBytes"]
    wanted = math.ceil(capacity * 3 / 2 / align) * align
    target = min(wanted, ceiling(rule, free, allocated)) // align * align
    return max(capacity, target)


def share(declared, percent, free, need):
    s = math.floor(free * percent / 100 / MIB) * MIB
    n = math.ceil(need / MIB) * MIB
    return max(min(declared, 67108864), min(declared, max(s, n)))


def fit(capacity, free, initial):
    room = max(0, free - initial) // MIB * MIB
    return max(min(capacity, 64 * MIB), min(capacity, room))


rule = json.load(sys.stdin)["elastic"]["products"]
G = 1 << 30
growth_cases = [(4 * G, 200 * G, 0), (4 * G, 30 * G, 0), (4 * G, 20 * G, 4 * G), (20 * G, 500 * G, 0), (30 * G, 500 * G, 0), (4 * G, 26 * G, 0)]
share_cases = [(25769803776, 2, 100 * G, 0), (25769803776, 2, 100 * G, 8 * G), (25769803776, 50, 100 * G, 0), (10 * G, 0, 0, 0), (40 * MIB, 10, G, 0)]
fit_cases = [(96 * G, 15 * G, 64 * MIB), (24 * G, 100 * G, 64 * MIB), (2 * G, 0, 64 * MIB), (40 * MIB, G, 64 * MIB), (24 * G, 24 * G + MIB, 64 * MIB), (24 * G, 24 * G + 64 * MIB, 64 * MIB)]
json.dump({
    "growth": [{"name": f"growth {i}", "capacity": c, "hostFree": f, "allocated": a, "expected": growth(rule, c, f, a)} for i, (c, f, a) in enumerate(growth_cases)],
    "share": [{"declared": d, "percent": p, "hostFree": f, "need": n, "expected": share(d, p, f, n)} for d, p, f, n in share_cases],
    "fit": [{"capacity": c, "hostFree": f, "initial": i, "expected": fit(c, f, i)} for c, f, i in fit_cases],
}, sys.stdout, indent=1)
