import json,sys
data=json.loads(sys.argv[1])
out=[]
for c in data["cases"]:
    distinct=c["files"]
    out.append({"observed":distinct,"accepted":distinct<=data["limit"]-2})
print(json.dumps(out))
