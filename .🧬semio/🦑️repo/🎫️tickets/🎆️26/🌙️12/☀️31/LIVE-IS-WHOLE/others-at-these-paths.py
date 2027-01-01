"""👥️ For the files of a stage laid from one Mac: what every other running Mac has at the path (nothing, the same bytes, other bytes), whether the author's Mac still has the stage's bytes, and how long the file has lain still there. Writes 🗑️generated/others-<stage>.json with the paths that pass. Reads only. Usage, from the checkout root: python3 -I others-at-these-paths.py <stage> <g1-mXX> <quiet minutes>"""
import collections,json,os,subprocess,sys,time
st,a,quiet=sys.argv[1],sys.argv[2],float(sys.argv[3]);S=os.path.expanduser("~/.local/share/semio/"+st+"/");b=json.load(open(S+"stage.json",encoding="utf8"))["bases"];sums={r["path"]:r for r in json.load(open(S+"rows.json",encoding="utf8"))};dirs=sorted({os.path.dirname(p) for p in b});M=["g1-"+m for m in("m01","m07","m10","m14","m15","m16","m18","m21")];bad=collections.defaultdict(list)
def call(m,v,q):
    for _ in range(3):
        try:return json.loads(subprocess.run(["repo","fleet","mesh","call",m,v,"--json","--language=en","--input="+json.dumps(q,ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout)["result"]["rows"]
        except Exception:time.sleep(2)
    return None
for m in M:
    at={};dumb=False
    for i in range(0,len(dirs),40):
        r=call(m,"listing",{"dirs":dirs[i:i+40]})
        if r is None:dumb=True;break
        for w in r:
            for e in w.get("entries",[]):
                p=(w["dir"]+"/" if w["dir"] else "")+e[0]
                if p in b:at[p]=(e[2],e[3]/1000)
    if dumb:[bad[p].append(m+" silent") for p in b];print(m,"silent");continue
    if m!=a:
        have=list(at);same=0
        for i in range(0,len(have),20):
            for r in call(m,"read",{"paths":have[i:i+20]}) or [{"path":p} for p in have[i:i+20]]:
                if r.get("sha256")==sums[r["path"]]["sha256"]:same+=1
                else:bad[r["path"]].append(m+" has "+str(r.get("sha256"))[:8])
        print(m,"has",len(have),"of them,",same,"the same");continue
    for p in b:
        if p not in at:bad[p].append("gone there")
        elif at[p][0]!=sums[p]["bytes"]:bad[p].append("changed since")
        elif time.time()-at[p][1]<quiet*60:bad[p].append("written "+time.strftime("%T",time.localtime(at[p][1])))
for p in b:
    if os.path.lexists(p):bad[p].append("live has it now")
ok=[p for p in b if p not in bad];json.dump({"at":time.strftime("%T"),"ok":ok,"bad":bad},open(os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/others-"+st+".json","w",encoding="utf8"),ensure_ascii=False,indent=0);print(time.strftime("%T"),len(ok),"pass");[print("  ",p[-90:],w) for p,w in bad.items()]
