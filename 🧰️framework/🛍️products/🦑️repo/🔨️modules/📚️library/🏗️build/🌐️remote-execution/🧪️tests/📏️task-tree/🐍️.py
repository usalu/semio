import json,sys
cases=json.load(sys.stdin)
out=[]
for case in cases:
    cur={};peak={}
    for step in case["steps"]:
        for task,value in step.items():
            if value is None:continue
            cur[task]=value;peak[task]=max(peak.get(task,0),value)
    out.append({"usage":{t:cur[t] for t in case["live"] if t in cur},"peak":{t:peak.get(t) for t in case["tasks"]}})
print(json.dumps(out))
