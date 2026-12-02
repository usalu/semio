"""🐍️ Independent Python model of the capacity lane decision: reads {policy, asks} on stdin and writes one decision per ask."""
import json
import sys


def decide(policy, ask):
    if ask["interactive"]:
        lane = "interactive"
    elif ask["phase"] in policy["highMemoryPhases"]:
        lane = "highMemory"
    else:
        lane = "general"
    reserve = min(policy["interactiveReserveMegabytes"], ask["budgetMegabytes"])
    in_reserve = min(ask["interactiveHeldMegabytes"], reserve)
    overflow = ask["interactiveHeldMegabytes"] - in_reserve
    shared = max(0, ask["budgetMegabytes"] - reserve - ask["generalHeldMegabytes"] - ask["highMemoryHeldMegabytes"] - overflow)
    room = reserve - in_reserve + shared if lane == "interactive" else shared

    def answer(verdict, reason, grant, retry):
        return {"lane": lane, "verdict": verdict, "reason": reason, "grantMegabytes": grant, "retryMilliseconds": retry, "roomMegabytes": room}

    def wait(reason):
        if ask["waitedMilliseconds"] >= policy["aloneMilliseconds"] and ask["runningTotal"] == 0:
            return answer("alone", "alone-fits", ask["needMegabytes"], 0)
        return answer("wait", reason, 0, policy["pollMilliseconds"])

    if ask["needMegabytes"] > ask["budgetMegabytes"]:
        return answer("refuse", "exceeds-budget", 0, 0)
    if lane == "highMemory" and ask["highMemoryRunning"] >= policy["highMemoryConcurrent"]:
        return wait("high-memory-busy")
    if lane == "general" and ask["oldestHighMemoryWaitMilliseconds"] >= policy["starveMilliseconds"]:
        return wait("starved-high-memory-drain")
    if room < ask["needMegabytes"]:
        return wait("no-room")
    return answer("admit", "fits", min(max(ask["wantedMegabytes"], ask["needMegabytes"]), room), 0)


data = json.load(sys.stdin)
json.dump([decide(data["policy"], ask) for ask in data["asks"]], sys.stdout)
