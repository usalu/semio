"""✂️ Makes a new stage from the files of another one that live does not have yet with the same content; bases are live's sums now. A file whose live text is neither the stage's base nor its result is refused, so nobody's newer text is overwritten. Usage, from the checkout root: python3 -I rest-of-a-stage.py <stage folder> <new stage folder> <id> <title>"""
import hashlib,json,os,shutil,sys
A,N,i,t=sys.argv[1:5];J=json.load(open(A+"/stage.json"));assert not os.path.exists(N);sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
B={};kept=[]
for p,h in J["bases"].items():
    l,s=sha(p),sha(f"{A}/tree/{p}")
    if l==s:continue
    if l is not None and l!=h:kept.append(p);continue
    B[p]=l if l is not None else h
    q=f"{N}/tree/{p}";os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copy2(f"{A}/tree/{p}",q)
if kept:print("REFUSED, live moved on:",*kept,sep="\n  ");sys.exit(1)
json.dump({"version":1,"id":i,"lane":"agent","title":t,"after":[],"deletes":[],"bases":B},open(N+"/stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files");[print(" ",(B[p] or "new")[:8],p[-100:]) for p in B]
