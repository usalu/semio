import json,sys
S=sys.argv[1]
for t in ["now","noabc","preseal"]:
    d=json.load(open(f"{S}/{t}.worker.json"))
    a=[x for r in d["testResults"] for x in r["assertionResults"]]
    f=sorted(x["title"] for x in a if x["status"]=="failed")
    print(t,d["numPassedTests"],d["numFailedTests"],[r.get("message","")[:600] for r in d["testResults"] if r.get("message")])
    open(f"{S}/{t}.failed.txt","w").write("\n".join(f)+"\n")
    if t=="now":
        for x in a:
            if x["status"]=="failed": print("-",x["title"],"::",x["failureMessages"][0].split("\n")[0][:170])
