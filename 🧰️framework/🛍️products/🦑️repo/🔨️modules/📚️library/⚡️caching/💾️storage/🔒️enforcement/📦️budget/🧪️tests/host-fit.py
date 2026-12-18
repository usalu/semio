"""🐍️ Independent oracle of the host fit of a worker: python3 -I host-fit.py PLATFORM < host-fit.json prints the expected answers of every case (floor, reserve, rust capacity, fit refusal, ledger admission) from the policy numbers of the document alone."""
import json, math, sys
MIB = 1048576
GIB = 1 << 30
doc = json.load(sys.stdin)
p = doc["policy"]


def floor(volume):
    return max(p["floorMinimumBytes"], min(p["floorMaximumBytes"], -(-volume * p["floorPercent"] // 100)))


def reserve(volume):
    return max(p["reserveFloorBytes"], min(p["reserveCeilingBytes"], -(-(volume * p["reservePercent"] // 100) // GIB) * GIB))


def fit(capacity, free):
    room = max(0, free - p["initialBytes"]) // MIB * MIB
    return max(min(capacity, 64 * MIB), min(capacity, room))


def rust(free):
    declared = p["rustDeclaredBytes"]
    declared = declared // MIB * MIB if declared <= p["platformCapBytes"][sys.argv[1]] else p["platformCapBytes"][sys.argv[1]]
    share = free * p["rustSharePercent"] // 100 // MIB * MIB
    need = -(-p["rustNeedBytes"] // MIB) * MIB
    return fit(max(min(declared, 64 * MIB), min(declared, max(share, need))), free)


def refuses(free):
    return free < p["rustNeedBytes"] + p["initialBytes"]


def admitted(volume, free, held, declared):
    charge = min(declared, p["growthReserveBytes"])
    return charge <= free - max(floor(volume), reserve(volume)) - held


for case in doc["cases"]:
    print(json.dumps({"floorBytes": floor(case["volumeBytes"]), "reserveBytes": reserve(case["volumeBytes"]), "rustBytes": rust(case["freeBytes"]), "rustRefused": refuses(case["freeBytes"]), "parentAdmitted": admitted(case["volumeBytes"], case["freeBytes"], case["heldBytes"], case["parentBytes"])}))
