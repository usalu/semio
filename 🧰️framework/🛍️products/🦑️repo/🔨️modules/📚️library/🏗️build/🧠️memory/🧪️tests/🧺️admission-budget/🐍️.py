"""🐍️ Independent oracle of the admission budget: pressure depends on the growth of owners in flight only; what finished owners retain never lowers the headroom."""
import json, math, os, sys

vector = json.load(open(os.path.join(os.path.dirname(__file__), "🔣️.json"), encoding="utf8"))
r = vector["retention"]
retained = 0
inflight = 0
out = []
for step in r["steps"]:
    if step["do"] == "finish":
        retained += step["ownerGrowthMegabytes"]
    else:
        inflight = step["ownerGrowthMegabytes"]
    headroom = r["budgetMegabytes"] - inflight
    out.append(headroom < r["floorMegabytes"])
expected = [s["pressure"] for s in r["steps"]]
if out != expected:
    sys.exit("oracle disagrees: %r vs %r" % (out, expected))
print(json.dumps({"retained": retained, "pressure": out}))
