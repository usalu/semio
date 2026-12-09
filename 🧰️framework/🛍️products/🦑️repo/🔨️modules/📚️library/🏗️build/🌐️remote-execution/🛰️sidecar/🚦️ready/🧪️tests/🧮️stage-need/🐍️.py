#!/usr/bin/env python3
"""🐍️ Independent oracle of `readyStageNeedMegabytesV1`: it reads only the policy of the stage claim and the cases of `🔣️.json`. Python 3.9 compatible."""
import json,math,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(HERE,"..","..","..","..","🌡️load","🪑️stage-claim","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
def need(case):
    runs=case["runs"]+([{"stage":case["stage"],"outcome":"ok","peakMegabytes":case["hintMegabytes"]}] if "hintMegabytes" in case else [])
    peaks=sorted(r["peakMegabytes"] for r in runs if r["stage"]==case["stage"] and r["outcome"]=="ok" and r["peakMegabytes"] and r["peakMegabytes"]>0)[-policy["samples"]:]
    if not peaks: return 0
    index=max(0,math.ceil(len(peaks)*policy["percentile"]/100)-1)
    wanted=math.ceil(peaks[index]*(100+policy["marginPercent"])/100)
    ceiling=case["total"]*policy["maximumShareBasisPoints"]//10000
    learned=min(ceiling,max(policy["minimumMegabytes"],wanted))
    total=case["total"]
    floor=min(ready["memoryFloorMegabytes"],max(ready["memoryFloorMinimumMegabytes"],total*ready["memoryFloorShareBasisPoints"]//10000))
    return min(learned,max(0,total*ready["stageNeedShareBasisPoints"]//10000-floor))
ready=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
print(json.dumps([need(c) for c in json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))["needs"]]))
