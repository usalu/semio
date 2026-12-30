"""🐍️ Independent model of the retention ledger: the status of a window (puts, bytes, present share, drops by reason, median age in minutes, bytes per hour, need) and the blob bound that funds a retention target. Reads a JSON list of scenarios from stdin, writes the list of answers to stdout."""
import json
import sys

HOUR, MINUTE = 3600000, 60000


def status(scenario):
    now, window, events = scenario["now"], scenario["window"], scenario["events"]
    first = (now - window) // HOUR
    put_hours, ended_hours = {}, {}
    hours, puts, volume, drops, ages = set(), 0, 0, {"dangling": 0, "stale": 0, "age": 0, "budget": 0, "ended-output": 0}, []
    for event in events:
        hour = event["at"] // HOUR
        if hour < first or event["at"] > now:
            continue
        hours.add(hour)
        if event["type"] == "put":
            puts += 1
            put_hours[hour] = put_hours.get(hour, 0) + 1
        elif event["type"] == "volume":
            volume += event["bytes"]
        else:
            drops[event["reason"]] += 1
            if event["reason"] == "ended-output" and event.get("storedAt") is not None:
                stored = event["storedAt"] // HOUR
                if ended_hours.get(stored, 0) < put_hours.get(stored, 0):
                    ended_hours[stored] = ended_hours.get(stored, 0) + 1
            if event.get("storedAt") is not None and event["reason"] != "ended-output":
                ages.append((event["at"] - event["storedAt"]) // MINUTE)
    ages.sort()
    median = ages[(len(ages) + 1) // 2 - 1] * MINUTE if ages else None
    per_hour = -(-volume // len(hours)) if hours else 0
    present = scenario["present"]
    lasting = puts - sum(ended_hours.values())
    return {"puts": puts, "putBytes": volume, "presentShare": None if lasting == 0 else min(1, present / lasting), "drops": drops, "medianAgeMilliseconds": median, "bytesPerHour": per_hour, "needBytes": per_hour * scenario["targetHours"]}


def bound(case):
    value = min(max(case["share"], case["need"]), max(case["floor"], case["room"]))
    return {"boundBytes": value, "fundedHours": None if case["perHour"] == 0 else value // case["perHour"]}


def funded(case):
    return case["perHour"] > 0 and (case["bound"] // case["perHour"]) * 3600 < case["minimum"]


request = json.load(sys.stdin)
json.dump({"status": [status(s) for s in request["status"]], "bound": [bound(c) for c in request["bound"]], "funded": [funded(c) for c in request.get("funded", [])]}, sys.stdout)
