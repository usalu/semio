import json,hashlib,os,sys
Q="../H403/queue.txt"
L=[l.split() for l in open(Q).read().splitlines() if l.strip()]
by={q[0]:q for q in L}
sha=lambda b:hashlib.sha256(b).hexdigest()
def anc(i):
    seen=set();todo=[a for a in by[i][2].split(",") if a] if len(by[i])>2 else []
    while todo:
        x=todo.pop()
        if x in seen or x not in by:continue
        seen.add(x);todo+=[a for a in (by[x][2].split(",") if len(by[x])>2 else []) if a]
    return seen
target=sys.argv[1];d=json.load(open(by[target][1]+"/stage.json"))
A=anc(target)
for p,h in d["bases"].items():
    hs=[]
    for a in A:
        f=by[a][1]+"/tree/"+p
        if os.path.exists(f):hs.append((a,sha(open(f,"rb").read())[:8]))
    lp="/Users/ueli/Documents/semio/"+p
    lh=sha(open(lp,"rb").read())[:8] if os.path.exists(lp) else None
    print((h or "NEW")[:8],"live",lh,"holders",hs,p.split("modules/")[-1][-70:])
