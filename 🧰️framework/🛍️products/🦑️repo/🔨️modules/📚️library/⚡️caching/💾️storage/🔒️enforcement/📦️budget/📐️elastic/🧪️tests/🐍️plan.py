"""🐍️ Independent oracle of the cache image plan: python3 -I plan.py > plan-oracle.json prints the expected plan (sized or degraded, and its bytes) of every case from the arithmetic alone."""
import json
import sys

MIB = 1048576
G = 1 << 30


def plan(declared, percent, free, floor, minimum):
    share = max(0, free - floor) * percent // 100 // MIB * MIB
    minimum = -(-minimum // MIB) * MIB
    if share < minimum:
        return {"kind": "degraded", "bytes": min(declared, minimum)}
    return {"kind": "sized", "bytes": min(declared, share)}


cases = [
    ("a roomy host is sized by its share above the floor", 96 * G, 40, 100 * G, 17 * G, 8 * G),
    ("a share exactly at the minimum is sized", 96 * G, 40, 37 * G, 17 * G, 8 * G),
    ("a share one MiB below the minimum degrades", 96 * G, 40, 37 * G - 3 * MIB, 17 * G, 8 * G),
    ("a host below its floor degrades", 96 * G, 40, 10 * G, 17 * G, 8 * G),
    ("the declaration bounds the share", 10 * G, 40, 400 * G, 17 * G, 8 * G),
    ("a degraded plan never exceeds the declaration", 4 * G, 40, 20 * G, 17 * G, 8 * G),
    ("a fractional MiB share is aligned down", 96 * G, 33, 50 * G + 12345, 17 * G, 8 * G),
]
json.dump([{"name": n, "declared": d, "percent": p, "hostFree": f, "hostFloor": fl, "minimum": m, "expected": plan(d, p, f, fl, m)} for n, d, p, f, fl, m in cases], sys.stdout, indent=1)
