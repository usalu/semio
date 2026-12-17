import json,sys
x=json.load(open(sys.argv[1]))["input"]
s=sorted(x["subjects"],key=lambda r:(-r["megabytes"],r["pid"]))[:16]
g=sorted(x["grants"],key=lambda r:(-r["reservedMegabytes"],r["pid"]))[:16]
print(json.dumps({"subjects":[r["pid"] for r in s],"grants":[r["pid"] for r in g],"omittedSubjects":len(x["subjects"])-len(s),"omittedGrants":len(x["grants"])-len(g)}))
