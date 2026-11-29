import json
import sys


def decide(rule, case):
    every, window, overrun = rule["every"], rule["window"], rule["overrun"]
    poll, longest = rule["poll"], rule["longest"]
    offset = case["offset"]
    running = case["running"]
    unknown = running is None
    closure = case["closure"]
    fixed = list(case["fixed"]) + (list(closure) if unknown else [])
    if not fixed and not closure:
        return {"open": True, "reason": "free", "nextMs": None, "next": "", "waiting": []}

    def phase(ms):
        return ((ms // 60000 + offset) % 60) % every

    def start(ms):
        return (ms // 60000 - phase(ms)) * 60000

    def clock(ms):
        total = (ms // 60000 + offset) % 1440
        return "%02d:%02d" % (total // 60, total % 60)

    now, began = case["nowMs"], case["beginMs"]
    waiting = []
    for row in ([] if unknown else running):
        shared = [path for path in closure if path in set(row["closure"])]
        if shared:
            waiting.append({"id": row["id"], "command": row["command"], "paths": len(shared), "etaMs": row["etaMs"]})
    waiting.sort(key=lambda row: row["id"])
    open_reasons, wake, text, busy = [], [], "", False
    if fixed:
        if phase(now) < window:
            open_reasons.append("window")
        elif phase(began) < window and now < start(began) + (window + overrun) * 60000:
            open_reasons.append("overrun")
        else:
            nxt = start(now) + every * 60000
            wake.append(nxt)
            text = clock(nxt)
    if closure and not unknown:
        left = longest * 60000 - case["waitedMs"]
        if not waiting:
            open_reasons.append("safe-point" if case["waitedMs"] > 0 else "disjoint")
        elif left <= 0:
            open_reasons.append("maximum-wait")
        else:
            busy = True
            wake.append(now + min(poll * 1000, left))
    if wake:
        return {"open": False, "reason": "busy" if busy else "closed", "nextMs": min(wake), "next": text, "waiting": waiting}
    for reason in ["maximum-wait", "safe-point", "disjoint", "overrun", "window"]:
        if reason in open_reasons:
            return {"open": True, "reason": reason, "nextMs": None, "next": "", "waiting": waiting}
    raise SystemExit("no verdict")


document = json.load(sys.stdin)
print(json.dumps([decide(document["rule"], case) for case in document["cases"]]))
