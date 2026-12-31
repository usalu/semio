"""↩️ Takes the files for which m22 holds the shared text now out of the m22-now stages into ~/.local/share/semio/m22-now-UNDONE-THERE (the user decides about them), then repeats the forward and reverse name check per stage and over all, takes dependants out the same way, and drops nothing. Lands nothing.
Usage (from the checkout root): python3 -I m22-now-undone.py <work folder>"""
import glob,json,os,shutil,subprocess,sys
W=sys.argv[1].rstrip("/")+"/";L=os.path.expanduser("~/.local/share/semio/");HERE=os.path.dirname(os.path.abspath(__file__))+"/";U=L+"m22-now-UNDONE-THERE/"
C=json.load(open(W+"classes.json"));imp=json.load(open(W+"importers.json"))
out=json.load(open(U+"undone.json")) if os.path.isfile(U+"undone.json") else {"note":"Not a stage. The user decides. m22 holds the shared text for these files now, or they depend on such a file.","files":{}}
def take(stage,p,why):
    D=L+stage+"/";S=json.load(open(D+"stage.json"));q=U+"tree/"+p;assert not os.path.exists(q),q
    os.makedirs(os.path.dirname(q),exist_ok=True);shutil.move(D+"tree/"+p,q);out["files"][p]={"stage":stage,"base":S["bases"].pop(p),"why":why}
    json.dump(S,open(D+"stage.json","w"),ensure_ascii=False,indent=1);json.dump(out,open(U+"undone.json","w"),ensure_ascii=False,indent=1)
    for d,_,_ in os.walk(D+"tree",topdown=False):
        if d!=D+"tree" and not os.listdir(d):os.rmdir(d)
    if not S["bases"]:shutil.move(D.rstrip("/"),U+"emptied-"+stage[8:-6])
def stages():return {os.path.basename(d):sorted(json.load(open(d+"/stage.json"))["bases"]) for d in sorted(glob.glob(L+"m22-now-*-stage"))}
for name,P in stages().items():
    for p in P:
        if C.get(p,{}).get("m22-took-live"):take(name,p,"m22 holds the shared text now")
for turn in range(10):
    S=stages();sets={n:{"tree":L+n+"/tree","paths":P} for n,P in S.items()}
    union=W+f"union-{turn}-{os.getpid()}/";every=[]
    for n,P in S.items():
        for p in P:os.makedirs(os.path.dirname(union+p),exist_ok=True);shutil.copyfile(L+n+"/tree/"+p,union+p);every.append(p)
    sets["union"]={"tree":union.rstrip("/"),"paths":every}
    json.dump({"sets":sets,"importers":imp},open(W+"plan-after.json","w"),ensure_ascii=False)
    subprocess.run(["nice","bun",HERE+"m22-now-check.ts",W+"plan-after.json"],check=True,stderr=subprocess.DEVNULL)
    R=json.load(open(W+"plan-after.json.out.json"));found=0
    for n,o in R.items():
        for p,w in o["dropped"].items():
            owner=next((s for s,P in stages().items() if p in P),None)
            if owner:take(owner,p,"depends: "+w);found+=1
    print("turn",turn,"taken out as dependants",found)
    if not found:break
print("UNDONE-THERE",len(out["files"]));[print(" ",v["stage"][8:-6],v["why"][:200],p[-90:]) for p,v in out["files"].items()]
