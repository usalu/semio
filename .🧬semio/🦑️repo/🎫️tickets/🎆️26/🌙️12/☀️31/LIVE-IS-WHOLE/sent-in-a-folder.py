"""📮️ Every sending of files below a folder since a moment, by path: when, from which machine, which text, and whether live still has it. Reads the journals only. Usage, from the checkout root: python3 -I sent-in-a-folder.py <folder> <YYYY-mm-ddTHH:MM> [--json=file]"""
import glob,hashlib,json,os,sys,time
F,since=sys.argv[1],time.mktime(time.strptime(sys.argv[2],"%Y-%m-%dT%H:%M"));J=next((a[7:] for a in sys.argv if a.startswith("--json=")),None);R={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.getmtime(f)<since:continue
    m=f.split("origins/")[1].split("/")[0]
    for l in open(f,encoding="utf8",errors="replace"):
        if F not in l:continue
        q=json.loads(l)
        if q["path"].startswith(F):R.setdefault(q["path"],[]).append((int(q["hlc"].split("-")[0])/1000,m,q["operation"],q.get("sha256") or "",q.get("base") or ""))
live=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;out={}
for p,r in sorted(R.items()):
    r.sort();s=[x for x in r if x[0]>=since and x[1]!="g1-server"]
    if s:out[p]={"before":next((x[3] for x in reversed(r) if x[0]<since),None),"sent":s,"live":live(p)}
if J:json.dump(out,open(J,"w"),ensure_ascii=False,indent=1)
print(len(out),"files sent by machines since",sys.argv[2])
for p,o in out.items():print(" ".join(f"{time.strftime('%d.%H:%M',time.localtime(t))}/{m[3:]}/{op}/{s[:6]}" for t,m,op,s,b in o["sent"][-4:]),"| live",(o["live"] or "gone")[:6],"|",p[len(F):][-105:])
