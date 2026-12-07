import json,os,sys,re
ids=open(sys.argv[1]).read().split()
Q={l.split()[0]:l.split()[1] for l in open(sys.argv[2]) if l.strip()}
bad=0
for i in ids:
    s=Q.get(i)
    if not s:continue
    for r,_,fs in os.walk(s+"/tree"):
        for f in fs:
            p=os.path.join(r,f);rel=p[len(s)+6:]
            try:b=open(p,"rb").read()
            except Exception:continue
            t=b.decode("utf-8","replace")
            if re.search(r"^(<<<<<<< |>>>>>>> |\|\|\|\|\|\|\| )",t,re.M):print("MARKER",i,rel[-80:]);bad+=1
            if f.endswith(".json"):
                try:
                    j=json.loads(t)
                    if isinstance(j,dict) and isinstance(j.get("operations"),list):
                        n=[o.get("name") for o in j["operations"] if isinstance(o,dict)]
                        d={x for x in n if n.count(x)>1}
                        if d:print("DUPOPS",i,d);bad+=1
                except Exception as e:print("BADJSON",i,rel[-80:],str(e)[:60]);bad+=1
print("validate issues:",bad)
