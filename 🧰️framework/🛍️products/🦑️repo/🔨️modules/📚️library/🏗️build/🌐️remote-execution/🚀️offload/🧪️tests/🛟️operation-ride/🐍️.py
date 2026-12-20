import json,sys
v=json.load(sys.stdin)
out=[]
for c in v["cases"]:
    n=c["silentAttaches"]
    if n==0:out.append("done")
    elif not c["retrySilentAttach"]:out.append("declined:silent after attach")
    elif n*v["attachMilliseconds"]<=v["rideMilliseconds"]-v["attachMilliseconds"]:out.append("done")
    else:out.append("declined:the server stayed away")
print(json.dumps(out))
