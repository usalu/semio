"""🛰️ Independent reference of the fleet-only placement and of the lending allowance over the same vectors and policy."""
import json
import sys

vectors = json.load(open(sys.argv[1], encoding="utf-8"))
policy = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["Policy"]["const"]


def place(offers):
    waited, pause, waits, offered = 0, policy["retryPauseMilliseconds"], [], 0
    while True:
        offer = offers[min(offered, len(offers) - 1)]
        offered += 1
        if "result" in offer:
            return {"kind": "remote", "offered": offered, "waits": waits}
        if "declined" not in offer or offer["declined"] in policy["permanentReasons"]:
            return {"kind": "local", "offered": offered, "waits": waits}
        if waited >= policy["waitMaximumMilliseconds"]:
            return {"kind": "requeue", "offered": offered, "waits": waits}
        step = min(pause, policy["waitMaximumMilliseconds"] - waited)
        waits.append(step)
        waited += step
        pause = min(pause * 2, policy["retryPauseMaximumMilliseconds"])


def allowed(row):
    lend = policy["lend"]
    ramp = lend["initialClients"] + lend["stepClients"] * (row["waveMilliseconds"] // lend["stepMilliseconds"])
    memory = (row["availableMegabytes"] - lend["floorMegabytes"]) // lend["clientMegabytes"]
    return max(0, min(ramp, row["freeSlots"], lend["maximumClients"], memory))


json.dump({"placement": [place(row["offers"]) for row in vectors["placement"]], "allowance": [allowed(row) for row in vectors["allowance"]]}, sys.stdout)
