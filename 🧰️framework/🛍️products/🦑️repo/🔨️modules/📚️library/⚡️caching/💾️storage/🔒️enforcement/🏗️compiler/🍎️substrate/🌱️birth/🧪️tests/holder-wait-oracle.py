import json,sys
rows=json.load(open(sys.argv[1],encoding="utf8"))["rows"]
holders=json.load(open(sys.argv[2],encoding="utf8"))["$defs"]["Holders"]["const"]
wait,poll=holders["waitMilliseconds"],holders["pollMilliseconds"]
out=[]
for row in rows:
    waited=0
    judgements=0
    while True:
        judgements+=1
        held=judgements<=row["heldJudgements"]
        if not held:
            out.append({"result":row["after"],"pauses":judgements-1,"waited":None})
            break
        if waited>=wait:
            out.append({"result":"held","pauses":judgements-1,"waited":waited})
            break
        waited+=poll
print(json.dumps(out))
