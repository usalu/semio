"""🌗️ Independent model of when a sidecar of the agent or scheduler role restarts: a tick every 30 s looks at the edits so far; an own edit restarts after the own quiet period since the last own edit or the own maximum since the first, a library edit by the foreign numbers, whichever comes first.
Das unabhängige Modell des Neustarts eines Sidecars von Agent oder Planer."""
import json
import sys


def restart_at(request, case):
    tick = request["tickSeconds"]
    rules = {"own": request["own"], "library": request["foreign"]}
    edits = sorted(case["edits"], key=lambda e: e["at"])
    now = tick
    while now <= case["until"]:
        for kind, rule in rules.items():
            mine = [e["at"] for e in edits if e["kind"] == kind and e["at"] < now]
            if not mine:
                continue
            first, last = mine[0], mine[-1]
            if now - last >= rule["quietMilliseconds"] / 1000 or now - first >= rule["maximumDeferralMilliseconds"] / 1000:
                return now
        now += tick
    return None


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([restart_at(request, c) for c in request["cases"]], sys.stdout)
