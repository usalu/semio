"""📌️ Independent model of the pin pass and of the bound: sources in policy order, a blob once, size 0 only for the keep-absent sources, a blob that does not fit the ceiling dropped (the pass goes on), released = previous minus pinned; the bound = min(share, max(floor, cap - fixed - max(headroom, transient))) with fixed = pinned - own + held + leased + linked; under pressure the bound is min(bound, own pins - pressure) and never negative. Reads {"policy", "pins", "bounds"} from stdin and writes {"pins", "bounds"}.
Der unabhängige Rechner des Pin-Durchlaufs und der Grenze."""
import json
import sys


def pins(policy, case):
    sizes, ceiling = case["sizes"], case["ceiling"]
    seen, pinned, dropped, total, absent = set(), [], {s: 0 for s in policy["order"]}, 0, 0
    for source in policy["order"]:
        for blob in case["sources"].get(source, []):
            if blob in seen:
                continue
            seen.add(blob)
            size = sizes[blob]
            if size == 0 and source not in policy["keepAbsent"]:
                absent += 1
                continue
            if ceiling is not None and total + size > ceiling:
                dropped[source] += 1
                continue
            total += size
            pinned.append(blob)
    return {"pinned": pinned, "bytes": total, "dropped": dropped, "absent": absent, "released": sorted(set(case["previous"]) - set(pinned))}


def bound(case):
    cap = case["capBytes"]
    share = min(cap, max(cap * case["sharePercent"] // 100, case["needBytes"]))
    room, census = case.get("room"), case.get("census")
    pressure = max(0, case.get("pressureBytes", 0))

    def relieved(value, own):
        return value if pressure == 0 else max(0, min(value, own - pressure))

    if room is None or census is None:
        return relieved(share, share)
    fixed = census["pinnedBytes"] - min(census["ownPinnedBytes"], census["pinnedBytes"]) + census["heldBytes"] + census["leasedBytes"] + census["linkedBytes"]
    value = min(share, max(cap * room["floorPercent"] // 100, cap - fixed - max(cap * room["headroomPercent"] // 100, census.get("transientBytes", 0))))
    return relieved(value, min(census["ownPinnedBytes"], census["pinnedBytes"]))


request = json.load(sys.stdin)
json.dump({"pins": [pins(request["policy"], case) for case in request["pins"]], "bounds": [bound(case) for case in request["bounds"]]}, sys.stdout)
