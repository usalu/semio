"""⚖️ Why the files a machine works on again in every round do not leave, by the rules of the installed sync program (read in the text next to build e13d499a, 📮️publish, lines 256 to 598). Takes the saved texts of <m>-unsent.sqlite that no journal has for their path and whose content the store saw touched in the last <minutes>, and sorts each: R1 nobody ever sent the path: it waits for git's whole history, one failure holds all; R2 the path has a version of another machine and the file names no base: one git question each, 64 or 10 s a round; R3 its content is an older version; OPEN an open conflict row, passed over. Reads only.
Usage: python3 -I publish-reasons.py <m15> [minutes=20]"""
import collections,glob,json,os,re,sqlite3,sys,time
m=sys.argv[1];mins=float(sys.argv[2]) if len(sys.argv)>2 else 20;B="/Users/Shared/semio-store/v1/";L=os.path.expanduser("~/.local/share/semio/")
d=sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True,timeout=60);X={p:(s,t,b) for p,s,t,b in d.execute("select path,sha256,mtime_ms,bytes from files")};J=collections.defaultdict(list)
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in X:
            j=l.find('"sha256":"');k=l.find('"hlc":"');J[p].append((l[k+7:k+20],o,l[j+10:j+74] if j>=0 else None))
R=collections.Counter();E=collections.defaultdict(list);H=set();now=time.time();C={c["path"] for c in json.load(open(B+f"origins/g1-{m}/conflicts.json"))["conflicts"] if not c.get("resolved")};cold=0;stamps=[]
for p,(s,t,b) in X.items():
    v=sorted(J.get(p,[]))
    if v and v[-1][2]==s:continue
    try:at=os.stat(f"{B}blobs/{s[:2]}/{s}").st_mtime
    except OSError:at=0
    if now-at>mins*60:cold+=1;continue
    stamps.append(at);r="R1 new path, git's history" if not v else "R3 older content" if any(x[2]==s for x in v) else "R1 deleted path, no version now" if v[-1][2] is None else "R2 foreign version, no base" if v[-1][1]!="g1-"+m else "R0 own path, a new edit on its way"
    if p in C:r+=" (has a conflict row)"
    R[r]+=1;E[r].append((t,p,b))
print(time.strftime("%T"),m,"copy of",time.strftime("%d %H:%M",time.localtime(os.path.getmtime(L+m+"-unsent.sqlite"))),"| unsent and touched within",int(mins),"min:",sum(R.values()),"| unsent, not touched:",cold)
for r,n in R.most_common():
    a=sorted(E[r]);k=collections.Counter("ticket" if p.startswith(".🧬semio/") else "repo tool" if "🦑️repo/🔨️modules" in p else p.split("/")[0] for _,p,_ in a)
    print(f"{n:5} {r} | {sum(x[2] for x in a)>>10} KiB | written {time.strftime('%d %H:%M',time.localtime(a[0][0]/1000))} to {time.strftime('%d %H:%M',time.localtime(a[-1][0]/1000))} | {dict(k.most_common(4))}")
json.dump({r:[p for _,p,_ in a] for r,a in E.items()},open(L+m+"-reasons.json","w"),ensure_ascii=False)
stamps.sort();g=[b-a for a,b in zip(stamps,stamps[1:]) if b-a<20]
if g:print("seconds between two files: middle %.2f, in all %.0f s for %d files"%(sorted(g)[len(g)//2],sum(g),len(g)))
