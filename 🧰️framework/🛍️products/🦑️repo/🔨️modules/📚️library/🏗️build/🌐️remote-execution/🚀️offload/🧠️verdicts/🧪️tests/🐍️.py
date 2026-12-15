import hashlib,json,sys
v=json.load(open(sys.argv[1],encoding="utf8"))
out=[]
for c in v["cases"]:
    env=sorted(c["environment"].items())
    body={"args":c["args"],"cwd":c["cwd"],"environment":[list(r) for r in env],"recorded":sorted(c["recorded"]),"witness":[[p,v["stat"]] for p in c["witness"]]}
    out.append(hashlib.sha256(json.dumps(body,separators=(",",":"),ensure_ascii=False).encode("utf8")).hexdigest())
print(json.dumps(out))
