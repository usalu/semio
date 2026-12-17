"""Independent model of the idle collector admission and of the image reclaim verdict: reads the 32 input combinations, prints the verdicts."""
import json,sys
def verdict(i):
    if not i["belowReserve"] and not i["due"]: return ["skip",False,"not-due"]
    if not i["belowReserve"] and i["tooSoon"]: return ["skip",False,"too-soon"]
    comp="compilers-running" if i["compilersRunning"] else None
    if not i["hostFree"]:
        return ["queue",i["compilersRunning"],comp] if i["belowReserve"] else ["skip",False,"host-busy"]
    return ["run",i["compilersRunning"],comp]
print(json.dumps([verdict(i) for i in json.load(sys.stdin)]))
