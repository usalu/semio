import json,sys

def run(case,policy):
    ladder,forget=policy["ladderMilliseconds"],policy["episodeForgetMilliseconds"]
    episode=None
    out=[]
    for event in case["events"]:
        kind,now=event[0],event[1]
        if kind=="fault":
            step=0
            if episode is not None and now-episode["at"]<forget:step=min(episode["step"]+1,len(ladder)-1)
            episode={"step":step,"until":now+ladder[step],"at":now}
        elif kind=="success":episode=None
        else:
            if episode is None or now-episode["at"]>=forget:phase="closed"
            elif now<episode["until"]:phase="open"
            else:phase="half-open"
            out.append(phase)
        if kind=="fault":out.append(episode["step"])
    return out

doc=json.load(open(sys.argv[1]))
print(json.dumps({"results":[run(c,doc["policy"]) for c in doc["cases"]]}))
