import json,sys

def replay(case,probe):
    applies=case["applies"];mounted=None;flag=None;at=None;out=[]
    for step in case["steps"]:
        now=step["at"];mounted=step["mounted"]
        if step["op"]=="applies":applies=step["value"];continue
        if step["op"]=="mark":flag=step["value"];at=now;continue
        if at is None or now-at>=probe:
            flag=(not applies) or mounted;at=now
        out.append(flag)
    return out

doc=json.load(open(sys.argv[1]))
print(json.dumps({"answers":[replay(case,doc["probeMilliseconds"]) for case in doc["cases"]]}))
