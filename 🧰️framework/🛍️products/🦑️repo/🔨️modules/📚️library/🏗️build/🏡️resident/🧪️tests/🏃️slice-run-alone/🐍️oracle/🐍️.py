"""Independent oracle of the run-alone verdict: whether a minimal load the broker cannot fund runs alone on this machine."""
import json,math,sys
def verdict(policy,row):
    host=row["hostMegabytes"]
    ceiling=max(0,min(host*policy["ceilingBasisPoints"]//10000,host-policy["reserveMegabytes"])) if host>0 else 0
    wanted=math.ceil(row["peakMegabytes"]*policy["headroomBasisPoints"]/10000) if row["peakMegabytes"]>0 else 0
    reason="unmeasured" if row["peakMegabytes"]<=0 else "busy" if row["runningLoads"]>0 else "above-ceiling" if wanted>ceiling else "alone"
    return {"alone":reason=="alone","reason":reason,"ceilingMegabytes":ceiling,"wantedMegabytes":wanted}
data=json.load(sys.stdin)
print(json.dumps([verdict(data["policy"],row["input"]) for row in data["verdicts"]]))
