"""🐍️ Independent Python model of the verified dispatch: reads {policy, cases} on stdin; each case has unit, worker, probe, events, cacheHits; writes verdict and report per case."""
import json
import sys


def verify(policy, unit, worker, probe):
    def answer(verdict, reason, detail):
        return {"actionKey": unit["actionKey"], "verdict": verdict, "reason": reason, "detail": detail, "fallback": "local-queue" if verdict == "local" else "none", "probeMilliseconds": probe["milliseconds"]}

    if unit["needMegabytes"] < policy["expensiveMegabytes"]:
        return answer("offload", "cheap-unit", "")
    missing = sorted(need for need in unit["requires"] if need not in worker["capabilities"])
    if missing:
        return answer("local", "capability-missing", ",".join(missing))
    if worker["toolchain"] != unit["toolchain"]:
        return answer("local", "toolchain-mismatch", "%s (wanted %s)" % (worker["toolchain"] if worker["toolchain"] is not None else "none", unit["toolchain"]))
    if probe["casRoundTrip"] == "not-run":
        return answer("local", "cas-not-run", "")
    if probe["casRoundTrip"] == "failed":
        return answer("local", "cas-failed", probe["detail"])
    if probe["milliseconds"] > policy["probeBoundMilliseconds"]:
        return answer("local", "probe-timeout", "")
    return answer("offload", "verified", "")


def report(verdict, events, hits):
    totals = {"queued": 0, "running": 0, "suspended": 0, "done": 0}
    rows = sorted(events, key=lambda e: e["atMs"])
    for current, following in zip(rows, rows[1:]):
        totals[current["state"]] += following["atMs"] - current["atMs"]
    return {"actionKey": verdict["actionKey"], "queueMilliseconds": totals["queued"], "activeMilliseconds": totals["running"], "suspendedMilliseconds": totals["suspended"], "cacheHits": hits, "offload": {"verdict": verdict["verdict"], "reason": verdict["reason"], "detail": verdict["detail"]}}


data = json.load(sys.stdin)
out = []
for case in data["cases"]:
    verdict = verify(data["policy"], case["unit"], case["worker"], case["probe"])
    out.append({"verdict": verdict, "report": report(verdict, case["events"], case["cacheHits"])})
json.dump(out, sys.stdout)
