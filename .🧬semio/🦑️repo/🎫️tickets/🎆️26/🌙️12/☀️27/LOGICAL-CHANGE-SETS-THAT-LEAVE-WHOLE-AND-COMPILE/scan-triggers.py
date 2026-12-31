"""🧨️ Which waiting files make a machine read ALL journals in every publish pass (`history::stored_shas`, engine-history 80 to 93, called from 📮️publish 277 and 284 of the text next to build e13d499a): the content lies in the store already and this run of the sync program did not put it there, so it asks every journal whether somebody published it. One such file is enough. Known from here: the content was stored before the program's start (birth time of the blob), or a journal has it (another path, an older version, a landing of the hub). Reads only.
Usage: python3 -I scan-triggers.py <m03> <start of its sync program, "30 02:42"> [minutes=15]"""
import collections,glob,json,os,sqlite3,sys,time
m,start=sys.argv[1:3];mins=float(sys.argv[3]) if len(sys.argv)>3 else 15;B="/Users/Shared/semio-store/v1/";start=time.mktime(time.strptime(time.strftime("%Y %m ")+start,"%Y %m %d %H:%M"));d=sqlite3.connect("file:"+os.path.expanduser(f"~/.local/share/semio/{m}-unsent.sqlite")+"?mode=ro",uri=True,timeout=60);X=dict(d.execute("select path,sha256 from files"));last={};have=collections.defaultdict(list);S=set(X.values());size=0;t0=time.time();lines=0
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    size+=os.path.getsize(f);o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        lines+=1;i=l.find('"path":"');p=l[i+8:l.find('"',i+8)];j=l.find('"sha256":"');s=l[j+10:j+74] if j>=0 else None;k=l.find('"hlc":"');h=l[k+7:k+20]
        if p in X and h>last.get(p,("",))[0]:last[p]=(h,s,o)
        if s in S:have[s].append((h,o,p))
print(f"all journals: {size>>20} MiB, {lines} lines; read here line by line without parsing in {time.time()-t0:.0f} s");C=collections.Counter();E=collections.defaultdict(list)
for p,s in X.items():
    if last.get(p,(0,None))[1]==s:continue
    try:b=os.stat(f"{B}blobs/{s[:2]}/{s}")
    except OSError:continue
    if time.time()-b.st_mtime>mins*60:continue
    w="a journal has the content" if s in have else "stored before the program started" if b.st_birthtime<start else "no trigger: stored by this run";C[w]+=1;E[w].append((p,have.get(s,[("","","")])[-1]))
print(m,dict(C))
for w in E:
    if not w.startswith("no"):[print("  ",w,"|",p[-95:],"|",o,q[-50:] if q!=p else "same path") for p,(h,o,q) in E[w][:12]]
