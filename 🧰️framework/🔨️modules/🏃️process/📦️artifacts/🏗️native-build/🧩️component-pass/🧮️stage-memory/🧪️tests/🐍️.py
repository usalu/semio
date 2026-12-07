"""🧮️ Independent Python oracle for stage memory admission. A waiting stage first has to fit the memory grant beside the running stages (first come first served, the first stage that does not fit holds a reservation and later ones only start into memory left beside it; a stage larger than the grant runs alone), then it has to pass the host law of a compile unit (warden level and shedding, swap, free host memory). `scenarios` replay five stages through virtual time and report the concurrency, the peak and the makespan."""
import json, sys

INF = float("inf")


def admit_waiters(budget, allowance, running, waiters):
    parent = INF if allowance is None else allowance
    releases = list(running)
    available = min(budget, parent) - sum(running)
    count = len(running)
    shadow = None
    admitted = []
    for index, need in enumerate(waiters):
        if need > parent:
            continue
        if count == 0:
            admitted.append(index); count += 1; available -= need; releases.append(need)
            continue
        if shadow is None:
            if need <= available:
                admitted.append(index); count += 1; available -= need; releases.append(need)
                continue
            free = available
            for release in releases:
                if free >= need:
                    break
                free += release
            shadow = free - need
            continue
        if need > available or not need <= shadow:
            continue
        admitted.append(index); count += 1; available -= need; shadow -= need
    return admitted


def host_verdict(policy, host, need, unrealized, units, waited, granted, alone):
    level = host["level"]
    shed = level == "danger" or (level == "guard" and host.get("shedding", False))
    is_granted = granted and units == 0 and not shed
    own_overrun = alone and units == 0 and level == "guard" and host.get("trigger") == "grant"
    if not is_granted and not own_overrun and level in ("guard", "danger"):
        return None, "warden"
    if (host.get("swapOutBytesPerSecond") or 0) > policy["swapOutBytesPerSecond"]:
        return None, "swap"
    if is_granted:
        return True, "granted"
    if alone and units == 0 and (level == "calm" or own_overrun):
        return True, "alone"
    available = host["availableBytes"]
    if available is None:
        return True, "unknown"
    margin = host["totalBytes"] * policy["available"]["marginBasisPoints"] // 10000
    if need <= available - margin - unrealized:
        return True, "fits"
    if level == "calm" and units == 0 and waited >= policy["available"]["waitMilliseconds"]:
        return True, "waited-out"
    return None, "available"


def decide(policy, case):
    budget, allowance, running, waiters, host = case["budgetBytes"], case.get("allowanceBytes"), case["running"], case["waiters"], case["host"]
    grant = min(budget, INF if allowance is None else allowance)
    reserved = allowance is not None
    fitted = set(admit_waiters(budget, allowance, running, [min(need, grant) for need in waiters]))
    admitted, held = [], {}
    units, unrealized = len(running), sum(running)
    waited = case.get("waitedMilliseconds", [])
    for index in sorted(fitted):
        need = waiters[index]
        fits = reserved and need <= grant
        ok, reason = host_verdict(policy, host, need, unrealized, units, waited[index] if index < len(waited) else 0, fits, fits)
        if ok:
            admitted.append(index); units += 1; unrealized += need
        else:
            held[index] = reason
    for index in range(len(waiters)):
        if index not in fitted:
            held[index] = "grant"
    return {"admitted": admitted, "held": [held[index] for index in sorted(held)]}


def simulate(policy, scenario):
    stages, host = scenario["stages"], scenario["host"]
    waiting = list(range(len(stages)))
    running = []
    now = 0
    max_concurrent = peak = 0
    poll = policy["available"]["pollMilliseconds"]
    while waiting or running:
        verdict = decide(policy, {"budgetBytes": scenario["budgetBytes"], "allowanceBytes": scenario.get("allowanceBytes"), "running": [stages[i]["predictedBytes"] for _, i in running], "waiters": [stages[i]["predictedBytes"] for i in waiting], "waitedMilliseconds": [now] * len(waiting), "host": host})
        started = [waiting[k] for k in verdict["admitted"]]
        for index in started:
            waiting.remove(index)
            running.append((now + stages[index]["durationMs"], index))
        max_concurrent = max(max_concurrent, len(running))
        peak = max(peak, sum(stages[i]["predictedBytes"] for _, i in running))
        if running:
            now = min(end for end, _ in running)
            running = [(end, i) for end, i in running if end != now]
        elif waiting and not started:
            now += poll
    return {"maxConcurrent": max_concurrent, "peakBytes": peak, "makespanMs": now}


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        policy = json.load(handle)["definitions"]["Policy"]["const"]
    with open(sys.argv[2], encoding="utf-8") as handle:
        corpus = json.load(handle)
    print(json.dumps({"cases": [decide(policy, case["input"]) for case in corpus["cases"]], "scenarios": [simulate(policy, scenario) for scenario in corpus["scenarios"]]}))


main()
