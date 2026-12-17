"""♻️ Independent oracle of `reclaimHostGrantV1`: prints the verdict of every case of `🔣️.json` under the idle rules of `../🔣️.json`."""
import json
import os

here = os.path.dirname(os.path.abspath(__file__))
cases = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf-8"))["cases"]
rules = json.load(open(os.path.join(here, "..", "🔣️.json"), encoding="utf-8"))["idle"]


def verdict(case):
    grant = case["grant"]
    low, child, observed, reserved = case["lowAgeMilliseconds"], case["childlessAgeMilliseconds"], grant["observedMegabytes"], grant["reservedMegabytes"]
    if low is None or child is None or observed is None:
        return "keep"
    if grant["operation"] == "graph-plan" or "holder" in grant or grant.get("label") == "graph-farm" or grant.get("quiet"):
        return "keep"
    if observed * 10000 >= reserved * rules.get("releaseBasisPoints", rules["observedBasisPoints"]):
        return "keep"
    window = rules["childlessAfterMilliseconds"]
    if child < window or low < window:
        return "keep"
    return "idle"


print(json.dumps([verdict(case) for case in cases]))
