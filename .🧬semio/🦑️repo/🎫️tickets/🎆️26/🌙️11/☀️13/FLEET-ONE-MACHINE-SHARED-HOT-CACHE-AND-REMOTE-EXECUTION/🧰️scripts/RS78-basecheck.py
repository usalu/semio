import json,os,sys,hashlib
fix=sys.argv[1]=="fix";ids=set(open(sys.argv[2]).read().split())
for l in open("queue.txt"):
    q=l.split()
    if not q or q[0] not in ids:continue
    d=q[1];s=json.load(open(d+"/stage.json"));miss=0;fixed=0;mirror=0
    for p,h in s["bases"].items():
        if h is None or os.path.exists(d+"/base/"+h):continue
        m=d+"/base/"+p
        if os.path.isfile(m):
            b=open(m,"rb").read()
            if hashlib.sha256(b).hexdigest()==h:
                mirror+=1
                if fix:open(d+"/base/"+h,"wb").write(b);fixed+=1
                continue
        miss+=1
    if miss or mirror:print(q[0],"no-hash-file:",miss,"mirrored-match:",mirror,"fixed:",fixed)
