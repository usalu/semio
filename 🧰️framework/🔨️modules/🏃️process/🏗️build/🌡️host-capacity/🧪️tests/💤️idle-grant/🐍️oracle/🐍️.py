import json
import math
import os

here = os.path.dirname(os.path.abspath(__file__))
fixture = json.load(open(os.path.join(here, "..", "🔣️.json"), encoding="utf-8"))
rules = fixture["idle"]


def charged(case):
    grant = case["grant"]
    observed = grant["observedMegabytes"]
    low = case["lowAgeMilliseconds"]
    child = case["childlessAgeMilliseconds"]
    reserved = grant["reservedMegabytes"]
    if low is None or observed is None:
        return None
    if grant["operation"] == "graph-plan" or "holder" in grant or grant.get("label") == "graph-farm":
        return None
    if grant.get("quiet") or "lentAgeMilliseconds" in grant or grant.get("phase") == "rebuild":
        return None
    if observed * 10000 >= reserved * rules.get("releaseBasisPoints", rules["observedBasisPoints"]):
        return None
    long_window = low >= rules["afterMilliseconds"]
    short_window = child is not None and child >= rules["childlessAfterMilliseconds"] and low >= rules["childlessAfterMilliseconds"]
    if not (long_window or short_window):
        return None
    if observed <= 0 and grant.get("retainReservation"):
        return 0
    keep = rules.get("serviceKeepMegabytes", rules["keepMegabytes"]) if grant["operation"] in ("interactive-service", "unadmitted-run") else rules["keepMegabytes"]
    return min(reserved, max(keep, math.ceil(observed * rules["keepBasisPoints"] / 10000)))


print(json.dumps([charged(case) for case in fixture["cases"]]))
