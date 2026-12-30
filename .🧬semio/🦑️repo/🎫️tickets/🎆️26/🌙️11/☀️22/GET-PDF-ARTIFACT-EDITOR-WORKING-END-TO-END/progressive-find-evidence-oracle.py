"""🧮️ Independent owner/frontier/gesture evaluator for neutral Find cases."""
import copy
import json
import sys

fixture = json.load(sys.stdin)
positions = {"AlphaNeedle": [2, 600], "BetaNeedle": [3, 500, 639]}
def sample(row, locale, require_input=True):
    if not isinstance(row, dict) or row.get("query") not in positions: return False
    if require_input and row.get("input") != row.get("query"): return False
    scanned, hits, active = row.get("scanned"), row.get("hits"), row.get("active")
    if type(scanned) is not int or not 0 <= scanned <= 640 or row.get("total") != 640 or type(hits) is not int or hits != sum(page <= scanned for page in positions[row["query"]]) or row.get("complete") != (scanned == 640) or row.get("visible") is not True or not (row.get("live") == "polite" or row.get("role") == "status"): return False
    if active is not None and (type(active) is not int or not 0 <= active < hits): return False
    if hits == 0 and scanned < 640:
        progress = ("Searching…" if locale == "en" else "Suche läuft…") if scanned == 0 else (
            f"Searching, {scanned} of 640 pages scanned" if locale == "en" else f"Suche läuft, {scanned} von 640 Seiten durchsucht"
        )
        return row.get("text") == progress
    if hits == 0: count = "No matches" if locale == "en" else "Keine Treffer"
    elif active is not None: count = str(active + 1) + (" of " if locale == "en" else " von ") + str(hits)
    elif hits == 1: count = "1 match" if locale == "en" else "1 Treffer"
    else: count = str(hits) + (" matches" if locale == "en" else " Treffer")
    suffix = (" – searching, page " + str(scanned) + " of 640") if locale == "en" else (" – Suche läuft, Seite " + str(scanned) + " von 640")
    return row.get("text") == count + ("" if scanned == 640 else suffix)

def assess(v):
    if not v or v.get("locale") not in ("en", "de") or v.get("fixtureVerified") is not True: return "independent-fixture-unverified"
    if not v.get("ownerWitnessAvailable"): return "search-owner-witness-unavailable"
    swap = v.get("supersede") or {}; old, latest, rows = swap.get("old"), swap.get("latest"), swap.get("samples")
    if not old or not latest or not isinstance(rows, list): return "query-overlap-not-observed"
    if old.get("query") != "AlphaNeedle" or old.get("complete") is not False or latest.get("query") != "BetaNeedle" or not old.get("epoch") or not latest.get("epoch") or old["epoch"] == latest["epoch"] or any(not old.get(key) or old.get(key) != latest.get(key) for key in ("source", "instance", "document", "revision")) or latest.get("acceptedWhileOldPending") is not True or latest.get("supersededPendingEpoch") != old.get("epoch"): return "query-overlap-not-observed"
    if not sample(old, v["locale"], False): return "dishonest-or-regressing-progress"
    if not rows or not any(row.get("complete") is False for row in rows): return "latest-pending-not-observed"
    previous = -1
    for row in rows:
        if any(row.get(key) != latest.get(key) for key in ("epoch", "source", "instance", "document", "revision", "query")): return "superseded-query-published"
        if not sample(row, v["locale"]) or row["scanned"] < previous: return "dishonest-or-regressing-progress"
        previous = row["scanned"]
    if not rows[-1].get("complete") or rows[-1].get("hits") != 3: return "latest-query-did-not-complete"
    for direction, query, page in (("next", "BetaNeedle", 3), ("previous", "AlphaNeedle", 600)):
        action = (v.get("actions") or {}).get(direction) or {}; start, result = action.get("pointerDown"), action.get("result")
        if not start or not result or start.get("complete") is not False or start.get("hits", 0) < 1 or start.get("active") is not None or not start.get("enabled") or not start.get("trusted") or not start.get("epoch") or any(not start.get(key) for key in ("source", "instance", "document", "revision")): return direction + "-pending-gesture-not-observed"
        if start.get("query") != query or not sample(start, v["locale"]) or any(result.get(key) != start.get(key) for key in ("epoch", "source", "instance", "document", "revision")) or result.get("query") != query or result.get("page") != page or result.get("complete") is not True or result.get("hits") != len(positions[query]): return direction + "-wrong-result"
        if not isinstance(action.get("elapsedMs"), (int,float)) or not 0 <= action["elapsedMs"] <= 30000 or not isinstance(action.get("maxHeartbeatGapMs"), (int,float)) or not 0 <= action["maxHeartbeatGapMs"] <= 1000 or action.get("dropped") != 0: return direction + "-unresponsive-or-unbounded-evidence"
    if v.get("errors") or v.get("faults") != 0 or v.get("droppedEvidence") != 0: return "browser-or-evidence-fault"
    return "pass"

output=[]
for case in fixture["cases"]:
    value=copy.deepcopy(fixture["base"])
    if case["path"] is not None:
        parts=case["path"].split("."); target=value
        for key in parts[:-1]: target=target[int(key)] if isinstance(target,list) else target[key]
        if isinstance(target,list): target[int(parts[-1])]=case["value"]
        else: target[parts[-1]]=case["value"]
    result=assess(value)
    assert result == case["expect"], (case["name"],result,case["expect"])
    output.append(result)
print(json.dumps(output))
