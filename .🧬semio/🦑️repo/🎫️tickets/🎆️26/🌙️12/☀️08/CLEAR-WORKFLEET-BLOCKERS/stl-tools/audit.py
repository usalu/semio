import json,glob,os,sys,time
S="/Users/Shared/semio-store/v1/origins"
o=sys.argv[1]; seg=int(sys.argv[2]); start=int(sys.argv[3])
f=f"{S}/{o}/segments/{seg:012d}.jsonl"
if not os.path.exists(f): print("no segment"); sys.exit(0)
data=open(f,"rb").read()[start:]
mine={}
n=0
for l in data.splitlines():
    if l.strip():
        try: e=json.loads(l)
        except: continue
        n+=1; mine[e["path"]]=e
paths=set(mine); cut=time.time()-3*86400; last={}
for oo in os.listdir(S):
    if oo==o: continue
    for g in glob.glob(f"{S}/{oo}/segments/*.jsonl"):
        if os.stat(g).st_mtime<cut: continue
        for l in open(g,"rb"):
            try: e=json.loads(l)
            except: continue
            p=e.get("path")
            if p in paths and (p not in last or e["hlc"]>last[p]["hlc"]): last[p]=e
st={"events":n,"paths":len(mine),"identical":0,"differs":0,"delete":0,"noprior":0}
bad=[]
for p,m in mine.items():
    h=last.get(p)
    if m["operation"]!="put": st["delete"]+=1; continue
    if not h: st["noprior"]+=1; continue
    if h["operation"]!="put" or h["sha256"]!=m["sha256"]: st["differs"]+=1; bad.append(p)
    else: st["identical"]+=1
print(json.dumps(st)); print(bad[:10])
