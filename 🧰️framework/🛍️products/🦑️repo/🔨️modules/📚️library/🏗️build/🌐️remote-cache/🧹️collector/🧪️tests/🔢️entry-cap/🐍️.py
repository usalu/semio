"""🔢️ Independent model of the collection plan of one store: dangling entries go first, then stale or unreached ones no claim or grace protects, then undeclared ones idle longer than the age, then, while the bytes with the reservations exceed the bound less the need or more entries remain than `maximumEntries`, the least valuable rest (below the minimum age last, then tier: stale or unreached 0, undeclared 1, live 2; least recently used first, ties by key) until nine tenths of the bound and of the entry count are reached; guarded entries are never taken. Reads a JSON list of requests from stdin and writes the list of planned drops (key and reason).
Das unabhängige Modell des Sammelplans eines Speichers."""
import json
import sys


def tier(verdict):
    if verdict is None or verdict == "undeclared":
        return 1
    return 2 if verdict in ("live", "grace") else 0


def plan(request):
    bounds, now, grace = request["bounds"], request["bounds"]["now"], request["graceMilliseconds"]
    stored, verdicts, claimed, dangling = request["storedAt"], request["verdicts"], set(request["claimed"]), set(request["dangling"])
    drops, kept, total = [], [], 0
    for row in request["rows"]:
        key, verdict, at = row["key"], verdicts.get(row["key"]), stored.get(row["key"])
        young = at is not None and now - at < grace
        if key in dangling:
            drops.append([key, "dangling"])
        elif verdict in ("stale", "unreached") and key not in claimed and not young:
            drops.append([key, "stale"])
        elif tier(verdict) < 2 and key not in claimed and bounds["maximumAgeMilliseconds"] > 0 and now - row["accessed"] > bounds["maximumAgeMilliseconds"]:
            drops.append([key, "age"])
        else:
            kept.append((row, tier(verdict), key in claimed or young, at is not None and "minimumAgeMilliseconds" in bounds and now - at < bounds["minimumAgeMilliseconds"]))
            total += row["size"]
    need, reserved, cap = bounds.get("need", 0), bounds.get("reserved", 0), bounds.get("maximumEntries")
    over_bytes, count = total + reserved > bounds["maximumBytes"] - need, len(kept)
    if over_bytes or (cap is not None and count > cap):
        target = bounds["maximumBytes"] * 9 // 10 - need if over_bytes else float("inf")
        most = cap * 9 // 10 if cap is not None and count > cap else float("inf")
        kept.sort(key=lambda item: (item[3], item[1], item[0]["accessed"], item[0]["key"]))
        for row, _, guarded, _ in kept:
            if total + reserved <= target and count <= most:
                break
            if guarded:
                continue
            drops.append([row["key"], "budget"])
            total -= row["size"]
            count -= 1
    return drops


json.dump([plan(request) for request in json.load(sys.stdin)], sys.stdout)
