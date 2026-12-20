"""Independent oracle of the birth of a lane image: recomputes every expected value of `🧫️fixtures/lane-birth.json` from its inputs and the authored numbers (shards.json protocol, budget policy, lane placement policy); exits non-zero on any difference.
usage: python3 🐍️lane-birth.py <fixture> <shards.json> <policy.json> <placement.json>"""
import json, sys

GIB = 1 << 30
fixture, shards, policy, placement = (json.load(open(path, encoding="utf8")) for path in sys.argv[1:5])
protocol = shards["definitions"]["Protocol"]["const"]
relief = shards["definitions"]["Relief"]["const"]
rule = policy["partitions"]["rust"]["imageShards"]
need = rule["roots"][0]["needBytes"]
align = protocol["alignBytes"]
cap = protocol["maximumImageBytes"]["darwin"]
floor_rule = protocol["volume"]["hostFloor"]


def host_floor(volume):
    return min(floor_rule["maximumBytes"], max(floor_rule["minimumBytes"], volume * floor_rule["basisPoints"] // 10000))


def want(n):
    return max(protocol["minimumImageBytes"], -(-(n * (100 + rule["headroomPercent"]) // 100) // align) * align)


def birth(case):
    if not case["homeMounted"] or case["occupied"]:
        return {"kind": "home"}
    volume, free = case["volumeBytes"], case["hostFreeBytes"]
    floor = host_floor(volume)
    sized = min(cap // align * align, want(max(need, case.get("measuredBytes") or 0)))
    room = max(0, free - floor) // align * align
    if room < want(need):
        return {"kind": "refused", "reason": "host-free"}
    keep = max(floor, relief["criticalHostFreeBytes"])
    available = max(0, min(free - keep, free * rule["hostFreeReservePercent"] // 100))
    fitted = min(sized, available // align * align)
    smallest = max(min(placement["minimumBirthBytes"], sized), min(need + align, sized))
    if fitted <= 0 or fitted < smallest:
        return {"kind": "refused", "reason": "host-free"}
    return {"kind": "born", "capacityBytes": min(fitted, cap // align * align, room)}


bad = 0
for case in fixture["cases"]:
    got = birth(case["input"])
    if got != case["expected"]:
        bad += 1
        print("MISMATCH", case["name"], got, case["expected"])
print("lane-birth oracle:", len(fixture["cases"]), "cases,", bad, "mismatches")
sys.exit(1 if bad else 0)
