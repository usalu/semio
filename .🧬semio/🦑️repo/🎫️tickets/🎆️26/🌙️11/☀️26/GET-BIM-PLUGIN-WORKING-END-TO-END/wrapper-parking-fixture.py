import json
from math import floor

cases = [
    {"id":"local-hit", "probe":"local-hit", "wait":False, "expected":["probe","local-hit"]},
    {"id":"fleet-hit", "probe":"fleet-hit", "wait":False, "expected":["probe","fleet-hit"]},
    {"id":"offload", "probe":"offloaded", "wait":False, "expected":["probe","offloaded"]},
    {"id":"local-ready", "probe":"miss", "wait":False, "expected":["probe","miss","compile"]},
    {"id":"park-then-hit", "probe":"miss", "wait":True, "recheck":"fleet-hit", "expected":["probe","miss","release-claim","native-wait","fresh-probe","fleet-hit"]},
    {"id":"park-then-compile", "probe":"miss", "wait":True, "recheck":"miss", "expected":["probe","miss","release-claim","native-wait","fresh-probe","miss","compile"]},
    {"id":"park-cancel", "probe":"miss", "wait":True, "cancel":True, "expected":["probe","miss","release-claim","native-wait","cancel"]},
]
def model(row):
    events=["probe",row["probe"]]
    if row["probe"]!="miss": return events
    if not row["wait"]: return events+["compile"]
    events += ["release-claim","native-wait"]
    if row.get("cancel"): return events+["cancel"]
    events += ["fresh-probe",row["recheck"]]
    return events+(["compile"] if row["recheck"]=="miss" else [])
for row in cases: assert model(row)==row["expected"],row["id"]
per=982.2/18
for live in range(19):
    measured=live*per
    assert abs(measured-(982.2*live/18))<1e-9
print(json.dumps({"cases":len(cases),"measured_mean_mib_per_bun":round(per,2),"current_18_mib":982.2,"illustrative_2_bun_mib":round(2*per,1),"illustrative_gross_delta_mib":round(16*per,1),"native_memory_and_restart_cost":"unmeasured"},sort_keys=True))
