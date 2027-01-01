"""⏲️ Estimates what it cost tonight that two workspaces cannot share units: crates a carried check compiled in one workspace although an earlier carried check of the same night had compiled the same crate, from the same source text as far as the folders still allow to compare, in another workspace. Time per unit is the job's own seconds over its compiled units, less an eighth of a second per restored one. By reading only. Usage: python3 -I drift-minutes.py"""
import collections,glob,json,os,re
R=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/");J=[]
W={}
for l in open(R+"pool.jsonl",encoding="utf8"):
    if l.strip():x=json.loads(l);W[x["id"]]=(x["workspace"],x["action"],x.get("target"))
for f in glob.glob(R+"queue-g1-m*.results.jsonl"):
    m=f.split("queue-")[1].split(".")[0]
    for l in open(f):
        if not l.strip():continue
        d=json.loads(l);b=d["id"].split("@")[0]
        if b not in W or W[b][1]!="check" or not d.get("from"):continue
        p=R+f"queue-{m}-{d['id']}.out"
        if not os.path.exists(p):continue
        t=open(p,errors="replace").read();u=json.loads(d.get("units") or "{}");J.append((d["from"],m,d["id"],W[b][0],set(re.findall(r"\[units\] miss (\S+) ",t)),u.get("build.units.compiled",0),u.get("build.units.restored.local",0)+u.get("build.units.restored.fleet",0),d["seconds"]))
J.sort();seen=collections.defaultdict(dict);tot=0;sec=0;allc=0;alls=0
for a,m,i,w,miss,c,r,s in J:
    other={x for x in miss if any(v!=w for v in seen[x])};same={x for x in miss if w in seen[x]}
    per=max(0,s-r/8)/c if c else 0;n=min(len(other),c);tot+=n;sec+=n*per;allc+=c;alls+=s
    if len(other)>20:print(a[5:16],m,i,w[-20:],"compiled",round(c),"| also compiled before in another workspace",len(other),"| in the same one before",len(same),f"| {per:.2f} s a unit")
    for x in miss:seen[x][w]=a
print(f"{len(J)} checks, {alls/60:.0f} minutes, {allc:.0f} compiled; of these {tot:.0f} units had been compiled in another workspace: about {sec/60:.0f} minutes")
P={};
for l in open(R+"pool.jsonl",encoding="utf8"):
    if l.strip():x=json.loads(l);P[x["id"]]=(x["folder"],x["packages"],x.get("kind"))
folder={"5235a77667818f00bb5e5d0048b3580b0629bbae93cb891fe47943dd0906d3ce":"whole-57-mends-folder"};done=collections.defaultdict(dict);tt=0;ss=0
print("--- same source folder, other packages asked for")
for a,m,i,w,miss,c,r,s in J:
    f,p,k=P[i.split("@")[0]];f=folder.get(f,f);again={x for x in miss if any(q!=(p,k) for q in done[(f,x)])};per=max(0,s-r/8)/c if c else 0;n=min(len(again),c)
    if n>20:print(a[5:16],m,i,"compiled",round(c),"again",n,"|",round(n*per/60,1),"minutes")
    tt+=n;ss+=n*per
    for x in miss:done[(f,x)][(p,k)]=1
print(f"{tt:.0f} units, about {ss/60:.0f} minutes")
