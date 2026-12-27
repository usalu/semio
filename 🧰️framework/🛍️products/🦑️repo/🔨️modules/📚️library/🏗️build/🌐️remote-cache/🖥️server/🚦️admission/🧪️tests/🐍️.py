"""🚦️ Independent model of the admission of the cache server: at most `ceiling` requests run; a peer holds at most max(peerFloor, ceil(ceiling * peer%)) of them (never more than the ceiling) but only while at least ceil(ceiling * peerContention%) requests run (below that a single peer may take every slot), bulk bodies at most max(1, floor(ceiling * bulk%)), writes at most max(1, floor(ceiling * write%)) of the running and max(1, floor(queue * write%)) of the waiting requests, background requests at most max(1, floor(ceiling * background%)) while a foreground request runs or waits (otherwise all slots), the queue has max(1, ceil(ceiling * queue%)) places; a request that fits runs at once, otherwise it waits first-in first-out and runs when the first waiting request that fits is reached after a release, or is refused after waitMilliseconds (reason: ceiling, peer, bulk, whatever blocks it then) or at once when the queue is full (reason queue); the status request may take one slot above the ceiling. A refusal's retry-after is retryAfterMin + floor(random * (span + 1)) with span = ceil((max - min) * fill), fill = share of the queue in use (1 when the queue is full or the request is the status request). Reads {"policy", "scenarios"} from stdin and writes {"results": [...]} (the outcome rows of every scenario, in order of resolution).
Der unabhängige Rechner der Zulassung des Cache-Servers."""
import json
import math
import sys


def run(policy, scenario):
    ceiling = scenario["ceiling"]
    rules = {**policy, **scenario.get("policy", {})}
    peer_cap = min(ceiling, max(rules["peerFloor"], math.ceil(ceiling * rules["peerPercentOfCeiling"] / 100)))
    contention = math.ceil(ceiling * rules["peerContentionPercentOfCeiling"] / 100)
    bulk_cap = max(1, ceiling * rules["bulkPercentOfCeiling"] // 100)
    write_cap = max(1, ceiling * rules["writePercentOfCeiling"] // 100)
    background_cap = max(1, ceiling * rules["backgroundPercentOfCeiling"] // 100)
    queue_cap = max(1, math.ceil(ceiling * rules["queuePercentOfCeiling"] / 100))
    write_queue_cap = max(1, queue_cap * rules["writePercentOfCeiling"] // 100)
    randoms = scenario.get("random", [])
    drawn = 0
    running = {}
    waiting = []
    out = []
    status_slot = [None]
    now = 0

    def foreground_present():
        return any(not held["background"] for held in running.values()) or any(not entry["request"]["background"] for entry in waiting)

    def blocker(request):
        if len(running) >= ceiling:
            return "ceiling"
        if sum(1 for held in running.values() if held["peer"] == request["peer"]) >= peer_cap and len(running) >= contention:
            return "peer"
        if request["bulk"] and sum(1 for held in running.values() if held["bulk"]) >= bulk_cap:
            return "bulk"
        if request["write"] and sum(1 for held in running.values() if held["write"]) >= write_cap:
            return "write"
        if request["background"] and sum(1 for held in running.values() if held["background"]) >= background_cap and foreground_present():
            return "background"
        return None

    def refusal(request, reason, fill):
        nonlocal drawn
        value = randoms[drawn % len(randoms)] if randoms else 0.0
        drawn += 1
        span = math.ceil((rules["retryAfterMaxSeconds"] - rules["retryAfterMinSeconds"]) * min(1, max(0, fill)))
        out.append({"id": request["id"], "at": now, "admitted": False, "reason": reason, "retryAfterSeconds": rules["retryAfterMinSeconds"] + math.floor(value * (span + 1))})

    def admit(request, since, above=False):
        running[request["id"]] = {"peer": request["peer"], "bulk": request["bulk"], "write": request["write"], "background": request["background"], "above": above}
        if above:
            status_slot[0] = request["id"]
        out.append({"id": request["id"], "at": now, "admitted": True, "waited": now - since})

    def pump():
        while True:
            fits = [entry for entry in waiting if blocker(entry["request"]) is None]
            first = next((entry for entry in fits if not entry["request"]["background"]), fits[0] if fits else None)
            if first is None:
                return
            waiting.remove(first)
            admit(first["request"], first["since"])

    def expire(upto):
        nonlocal now
        while True:
            due = [entry for entry in waiting if entry["since"] + rules["waitMilliseconds"] <= upto]
            if not due:
                return
            first = min(due, key=lambda entry: entry["since"])
            now = first["since"] + rules["waitMilliseconds"]
            waiting.remove(first)
            reason = blocker(first["request"]) or "ceiling"
            refusal(first["request"], reason, (len(waiting) + 1) / queue_cap)

    for event in scenario["events"]:
        expire(event["at"])
        now = event["at"]
        if event["op"] == "release":
            held = running.pop(event["id"], None)
            if held is not None and held["above"]:
                status_slot[0] = None
            pump()
        elif event["op"] == "enter":
            request = {"id": event["id"], "peer": event.get("peer", ""), "bulk": bool(event.get("bulk")), "write": bool(event.get("write")), "status": bool(event.get("status")), "background": event.get("priority") == "background"}
            reason = blocker(request)
            if reason is None:
                admit(request, now)
            elif request["status"] and status_slot[0] is None and reason == "ceiling":
                admit(request, now, True)
            elif request["status"] or len(waiting) >= queue_cap or (request["write"] and sum(1 for entry in waiting if entry["request"]["write"]) >= write_queue_cap):
                refusal(request, reason if request["status"] else "queue", 1)
            else:
                waiting.append({"request": request, "since": now})
    return out


payload = json.load(sys.stdin)
json.dump({"results": [run(payload["policy"], scenario) for scenario in payload["scenarios"]]}, sys.stdout)
