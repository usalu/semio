"""⏲️ Independent model of the rate-stretched restart debounce: a tick every 30 s looks at the edits made so far; the quiet period is gapFactor times the mean gap of the last `samples` edits of the last hour (clamped between the base and the ceiling), the maximum deferral is maximumFactor times the quiet period (clamped likewise); the restart is the first tick at which the last edit is quiet for long enough or the first edit is deferred for the maximum.
Das unabhängige Modell der an die Änderungsrate angepassten Neustart-Entprellung."""
import json
import sys


def limits(request, edits, now):
    base, rate = request["base"], request["rate"]
    recent = [e for e in edits if now - e <= rate["windowMilliseconds"] / 1000][-rate["samples"]:]
    if len(recent) < 2:
        return base["quietMilliseconds"] / 1000, base["maximumDeferralMilliseconds"] / 1000
    mean = (recent[-1] - recent[0]) / (len(recent) - 1)
    quiet = min(rate["quietCeilingMilliseconds"] / 1000, max(base["quietMilliseconds"] / 1000, round(rate["gapFactor"] * mean)))
    maximum = min(rate["maximumCeilingMilliseconds"] / 1000, max(base["maximumDeferralMilliseconds"] / 1000, quiet * rate["maximumFactor"]))
    return quiet, maximum


def restart_at(request, case):
    tick = request["tickSeconds"]
    edits = sorted(case["edits"])
    now = tick
    while now <= case["until"]:
        seen = [e for e in edits if e < now]
        if seen:
            quiet, maximum = limits(request, seen, now)
            if now - seen[-1] >= quiet or now - seen[0] >= maximum:
                return now
        now += tick
    return None


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([restart_at(request, c) for c in request["cases"]], sys.stdout)
