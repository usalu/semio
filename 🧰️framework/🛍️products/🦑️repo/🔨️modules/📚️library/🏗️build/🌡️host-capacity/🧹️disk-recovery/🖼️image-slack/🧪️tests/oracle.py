import json,sys
def decide(p,rows,need):
    out=[]
    for r in sorted(rows,key=lambda r:(-r["slackBytes"],r["id"])):
        floor=max(p["minimumSlackBytes"],-(-r["allocatedBytes"]*p["minimumSlackPercent"]//100))
        if r["id"] in p["servingProfiles"]:v="serving"
        elif r["id"] not in p["regrowProfiles"]:v="not-elastic"
        elif not r["mounted"]:v="unmounted"
        elif r["slackBytes"]<floor:v="below-floor"
        elif need<=0:v="not-needed"
        else:v="slack";need-=r["slackBytes"]
        out.append({"id":r["id"],"action":"retire" if v=="slack" else "skip","reason":v})
    return out
doc=json.load(sys.stdin)
json.dump([decide(doc["policy"],case["rows"],case["need"]) for case in doc["cases"]],sys.stdout)
