"""👥️ For the files of a stage laid from one Mac: what every other running Mac has at the path (nothing, the same bytes, other bytes), whether the author's Mac still has the stage's bytes, and how long the file has lain still there. Writes 🗑️generated/others-<stage>.json with the paths that pass. Reads only. Usage, from the checkout root: python3 -I others-at-these-paths.py <stage> <g1-mXX> <quiet minutes>"""
import collections,json,os,sys,time
st,a,quiet=sys.argv[1],sys.argv[2],float(sys.argv[3]);S=os.path.expanduser("~/.local/share/semio/"+st+"/");b=json.load(open(S+"stage.json",encoding="utf8"))["bases"];sums={r["path"]:r for r in json.load(open(S+"rows.json",encoding="utf8"))};dirs=sorted({os.path.dirname(p) for p in b});M=["g1-"+m for m in("m01","m07","m10","m14","m15","m16","m18","m21")];bad=collections.defaultdict(list)
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
for m in M:
    at={(d+"/" if d else "")+e[0]:(e[2],e[3]/1000) for d,es in ask_mac.listing(m,dirs).items() for e in es or [] if (d+"/" if d else "")+e[0] in b}
    if m!=a:
        have=list(at);same=0
        for p,r in ask_mac.read(m,have,large=True).items():
            if r and r.get("sha256")==sums[p]["sha256"]:same+=1
            else:bad[p].append(m+" has "+("one too large to read" if r and r.get("tooLarge") else str(r and r["sha256"])[:8]))
        print(m,"has",len(have),"of them,",same,"the same");continue
    for p in b:
        if p not in at:bad[p].append("gone there")
        elif at[p][0]!=sums[p]["bytes"]:bad[p].append("changed since")
        elif time.time()-at[p][1]<quiet*60:bad[p].append("written "+time.strftime("%T",time.localtime(at[p][1])))
for p in b:
    if os.path.lexists(p):bad[p].append("live has it now")
ok=[p for p in b if p not in bad];json.dump({"at":time.strftime("%T"),"ok":ok,"bad":bad},open(os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/others-"+st+".json","w",encoding="utf8"),ensure_ascii=False,indent=0);print(time.strftime("%T"),len(ok),"pass");[print("  ",p[-90:],w) for p,w in bad.items()]
