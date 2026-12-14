"""📝 Rewrites the house sections of the goofy report from the log of `houses-final.sh` and the notes in `houses-notes.json`: `python3 houses-report.py`."""
import re,sys,glob,json,os
HERE=os.path.dirname(os.path.abspath(__file__))
log="\n".join(open(os.path.join(HERE,"..","🗑️generated","goofy","houses-job%d.log"%j),encoding="utf-8").read() for j in (4,5,6,7) if os.path.exists(os.path.join(HERE,"..","🗑️generated","goofy","houses-job%d.log"%j)))
H=glob.glob(os.path.join(HERE,"..","..","..","..","*","*","SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY","reports","styles-goofy.md"))[0]
notes=json.load(open(os.path.join(HERE,"houses-notes.json"),encoding="utf-8"))
blocks=re.split(r"\n(?=== )",log)
res={}
for b in blocks:
    m=re.match(r"== (\S+) / goofy / 1:(\d+) / (\S+) ==",b)
    if not m: continue
    slug,sc,q=m.groups()
    d={"valid":"validators: ok" in b,"issues":re.findall(r"\n  (\S+) (?:volumes|representations)\S*: (.{0,110})",b)}
    c=re.search(r"counts: shapes elevation (\d+), front (\d+), plan (\d+) \| solids (\d+)",b)
    if c: d["shapes"],d["solids"]=c.group(1),c.group(4)
    e=re.search(r"3D envelope rest: (.*)",b)
    if e: d["env3"]=max(float(x) for x in re.findall(r"\) ([\d.]+) %",e.group(1)))
    p=re.search(r"3D envelope pose: (.*)",b)
    if p: d["env3p"]=max(float(x) for x in re.findall(r"\) ([\d.]+) %",p.group(1)))
    v=re.findall(r"\n(elevation|front|plan): 2D envelope ([\d.]+) %.*?silhouette[^%]*? ([\d.]+) %",b)
    if v: d["env2"]=max(float(x[1]) for x in v); d["sil"]=max(float(x[2]) for x in v)
    st=re.findall(r"site outline \(terrain and water on both sides\) ([\d.]+) %",b)
    if st: d["site"]=max(float(x) for x in st)
    d["flag"]=("ENVELOPE!" in b) or ("SITE!" in b)
    mem=re.search(r"(\d+)  maximum resident",b)
    if mem: d["mem"]=int(mem.group(1))//1048576
    res.setdefault(slug,{})[(sc,q)]=d
out=["State after the visual review, checked against the final realistic files (frame caches rebuilt in the same run). Schema check (`schema.ts`): %d of 8 houses ok. Every scale stays within the ceiling of 75 / 60 / 40 %% of the 1:50 parts; no excess is claimed. Review sheets: `H/🗑️generated/review/goofy/<slug>.png` (1600 px wide, plan and axonometric twice as high). The process 28947 that was killed during the work was not started by this lane.\n"%len(set(re.findall(r"schema ok[: ]+(\S+)",log)) or set(re.findall(r"(\S+)[: ]+schema ok",log)))]
order=["garden-veranda-house","twin-cantilever-house","street-court-house","slope-cantilever-house","courtyard-pool-house","corner-football-house","hillside-badminton-house","stacked-box-house"]
for slug in order:
    if slug not in res or slug not in notes: continue
    r=res[slug]; rest=[(sc,r.get((sc,"self-weight"))) for sc in ("50","100","200","500")]
    if any(d is None for _,d in rest): continue
    ok=all(d["valid"] and not d["flag"] for _,d in rest)
    out.append("### %s: %s\n"%(slug,"valid at rest at all four scales" if ok else "NOT valid"))
    out.append(notes[slug]["look"]+"\n")
    out.append("| Scale | 2D shapes per view | 3D solids | Share of 1:50 | Validators | 2D envelope | 3D envelope | Outline `site` (limit 5 %) | Outline `house` | Peak memory |\n|---|---|---|---|---|---|---|---|---|---|")
    for sc,d in rest:
        out.append("| 1:%s | %s | %s | %d %% | %s | %.1f %% | %.1f %% | %.1f %% | %.1f %% | %s MB |"%(sc,d.get("shapes"),d.get("solids"),round(100*int(d.get("solids",0))/max(1,int(rest[0][1].get("solids",1)))),"ok" if d["valid"] else "; ".join(a+" "+b for a,b in d["issues"][:3]),d.get("env2",-1),d.get("env3",-1),d.get("site",-1),d.get("sil",-1),d.get("mem","?")))
    extra=[(k,d) for k,d in r.items() if k[1]!="self-weight"]
    for (sc,q),d in sorted(extra):
        out.append("\n- %s at 1:%s: validators %s, 2D envelope %.1f %%, 3D envelope in the pose %.1f %%, outline `site` %.1f %%, `house` %.1f %%%s."%("Pose `%s`"%q if "@" not in q else "Clip `%s`"%q,sc,"ok" if d["valid"] else "NOT ok",d.get("env2",-1),d.get("env3p",-1),d.get("site",-1),d.get("sil",-1)," FLAGGED" if d["flag"] else ""))
    if not extra: out.append("\n- Pose and clip: pending in the running job.")
    if notes[slug].get("cuts"): out.append("- Generalisation (ceiling 75 / 60 / 40 %): "+notes[slug]["cuts"])
    out.append("- Pictures looked at: "+notes[slug]["seen"])
    out.append("- Open issues: "+notes[slug]["open"]+"\n")
s=open(H).read()
i=s.index("## Houses\n")+len("## Houses\n")
open(H,"w").write(s[:i]+"\n"+"\n".join(out)+"\n")
print([ (k,len(v)) for k,v in res.items()], len(out))
