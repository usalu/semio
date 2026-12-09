import json,sys
def program(command):
    words=command.split()
    return words[0].rsplit("/",1)[-1] if words else ""
def decide(case,policy):
    if case["platform"]!="darwin":
        return {"facts":None,"findings":[]}
    facts=[{"program":program(p["command"]),"pid":p["pid"],"rssMegabytes":p["rssMegabytes"],"cpuPercent":p["cpuPercent"]} for p in case["processes"] if program(p["command"]) in policy["programs"]]
    findings=[]
    for row in facts:
        if row["rssMegabytes"]>=policy["rssErrorMegabytes"]:
            findings.append(["host.event-daemon-heavy","error",row["program"]])
        elif row["rssMegabytes"]>=policy["rssWarnMegabytes"] or row["cpuPercent"]>=policy["cpuWarnPercent"]:
            findings.append(["host.event-daemon-heavy","warn",row["program"]])
    return {"facts":facts,"findings":findings}
if __name__=="__main__":
    data=json.load(open(sys.argv[1]))
    policy=json.load(open(sys.argv[2]))["eventDaemons"]
    bad=[c["name"] for c in data["cases"] if decide(c,policy)!=c["expect"]]
    print(json.dumps({"checked":len(data["cases"]),"mismatches":bad}))
    sys.exit(1 if bad else 0)
