import json, sys

def gate(row, threshold):
    if row["mode"] == "never": return (False, False, "never")
    if row["mode"] == "pin": return (True, True, "pin")
    if row.get("fleetRequired"): return (True, True, "fleet-required")
    if row["expensive"]:
        if row["fits"]: return (True, True, "final-beyond-host" if row.get("beyondHost") and row["broker"] == "wait" else "final")
        return (True, True, "final-beyond-host") if row.get("beyondHost") else (False, False, "final-wait")
    if row.get("small") and row["host"] != "held": return (False, False, "local-slot" if row["slotNow"] else "cheap")
    if row.get("fleetFirst"): return (True, False, "fleet-first")
    rated = row["worth"] in ("worth", "unmeasured") or row.get("worthIdle") == "worth"
    if row.get("fleetIdle") is not None and (rated or row.get("saturated")) and row["fleetIdle"]: return (True, False, "fleet-idle" if rated else "saturated")
    if row["slotNow"] and row["host"] == "admit" and row["broker"] != "wait": return (False, False, "local-slot", None if row.get("fleetIdle") is None else "idle" if row["fleetIdle"] else "busy")
    if not row["slotNow"] and row.get("fleetIdle"): return (True, False, "fleet-idle")
    if row["worth"] == "cheap" and row["host"] != "held": return (False, False, "cheap")
    if row["worth"] == "unmeasured" and not row["slotNow"] and row["slotWait"]: return (False, False, "unmeasured")
    if row["door"]: return (True, True, "door")
    if row["slotQueueMilliseconds"] >= threshold: return (True, True, "slot-queue")
    if row["host"] != "admit": return (True, True, "host-wait")
    if row["broker"] == "wait": return (True, True, "broker-wait")
    return (True, False, "headroom")

def worth(row):
    if row["cost"] is None: return "unmeasured"
    return "worth" if row["cost"] * max(1, row["loadPerCore"]) * 100 >= row["overhead"] * row["overheadPercent"] else "cheap"

def connect(row, base, maximum):
    load = row["loadPerCore"]
    return min(maximum, -(-int(base * max(1, 1 if load is None else load) * 1000000) // 1000000))

def overhead(row):
    return max(0, row["totalMilliseconds"] - row["executeMilliseconds"] - row["queuedMilliseconds"])

request = json.load(sys.stdin)
print(json.dumps({"gate": [list(gate(row, request["threshold"])) for row in request["rows"]], "worth": [worth(row) for row in request["worthRows"]], "overhead": [overhead(row) for row in request["overheadRows"]], "connect": [connect(row, request["connectMilliseconds"], request["connectMaximumMilliseconds"]) for row in request["connectRows"]], "status": [connect(row, request["statusMilliseconds"], request["statusMaximumMilliseconds"]) for row in request["statusRows"]], "probe": [connect(row, request["probeMilliseconds"], request["probeMaximumMilliseconds"]) for row in request["probeRows"]], "queue": [connect(row, request["queueMilliseconds"], request["queueMaximumMilliseconds"]) for row in request["queueRows"]]}))
