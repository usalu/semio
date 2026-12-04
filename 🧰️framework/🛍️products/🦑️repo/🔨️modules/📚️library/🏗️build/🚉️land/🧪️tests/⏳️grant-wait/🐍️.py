"""Independent reading of the capacity wait of a gate, written from the documented rule and not from the TypeScript: the files of one gate wait together, so the time of every finished wait plus the current one counts against one deadline; the gate asks the fleet to take the waiting file once, when its current wait reached the offload age; it says where it stands when the current wait or the last line is as old as the progress interval. usage: python 🐍️.py <vectors.json>; prints one answer per case as JSON."""
import json
import sys

vectors = json.load(open(sys.argv[1], encoding="utf8"))
rule = vectors["rule"]
answers = []
for case in vectors["cases"]:
    since = case.get("waitingSinceMs")
    current = 0 if since is None else max(0, case["nowMs"] - since)
    waited = case["finishedMs"] + current
    remaining = max(0, rule["deadlineMilliseconds"] - waited)
    last = since if since is None else max(case.get("progressedAtMs", since), since)
    answers.append({
        "waitedMs": waited,
        "remainingMs": remaining,
        "expired": remaining == 0,
        "offload": since is not None and not case["offloaded"] and current >= rule["offloadAfterMilliseconds"],
        "progress": since is not None and case["nowMs"] - last >= rule["progressMilliseconds"],
    })
print(json.dumps(answers))
