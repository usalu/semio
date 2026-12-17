import json,sys
def program(command):
    words=command.split()
    return words[0].rsplit("/",1)[-1] if words else ""
def decide(case,policy):
    if case["platform"]!="darwin":
        return {"facts":None,"finding":None}
    hung=sum(1 for p in case["processes"] if p["ageSeconds"]>=policy["hungAgeSeconds"] and program(p["command"]) in policy["hungPrograms"])
    helpers=sum(1 for p in case["processes"] if program(p["command"])==policy["helperProgram"])
    cancelled=case.get("cancelled",False)
    probe="failed" if cancelled else case["list"]
    images=None if cancelled else case["attachedImages"]
    orphans=None if images is None else max(0,helpers-images)
    facts={"probe":probe,"probeSeconds":policy["listProbeSeconds"],"hungProcesses":hung,"orphanImageHelpers":orphans}
    if probe=="timedOut":
        finding=["host.disk-arbitration-wedged","error"]
    elif hung>=policy["hungProcessesWarn"] or (orphans is not None and orphans>=policy["orphanImageHelpersWarn"]):
        finding=["host.disk-arbitration-hung-processes","warn"]
    else:
        finding=None
    return {"facts":facts,"finding":finding}
if __name__=="__main__":
    data=json.load(open(sys.argv[1]))
    policy=json.load(open(sys.argv[2]))["diskArbitration"]
    bad=[c["name"] for c in data["cases"] if decide(c,policy)!=c["expect"]]
    print(json.dumps({"checked":len(data["cases"]),"mismatches":bad}))
    sys.exit(1 if bad else 0)
