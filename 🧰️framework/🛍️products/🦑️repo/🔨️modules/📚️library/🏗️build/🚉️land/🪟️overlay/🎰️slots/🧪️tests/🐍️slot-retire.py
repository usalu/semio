"""🎰️ Oracle of retiring one warm slot: the refusal of every combination of facts, from the order missing, in use, queued, last finished, last used."""
import itertools
import json

cases = []
for exists, busy, queued, finished, other, latest in itertools.product([False, True], repeat=6):
    facts = {"exists": exists, "busy": busy, "queued": queued, "finished": finished, "otherFinished": other, "lastUsed": latest}
    refusals = [("missing", not exists), ("in-use", busy), ("queued", queued), ("last-finished", finished and not other), ("last-used", latest)]
    cases.append({"facts": facts, "reason": next((name for name, holds in refusals if holds), None)})
print(json.dumps(cases))
