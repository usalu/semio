"""🌊️ Finds what a machine sent WITHOUT naming a base over another machine's newer text, and merges it: the likely base is the earlier version of the path (any machine, before the overwritten head) with the fewest lines different from the sent text; then git merge-file of head, base and sent. Writes the merges to <folder>/<n>/{head,base,sent,merged,path}, never into the checkout. A clean merge can still be wrong when the guessed base is: read `m10 changed` and compare.
Usage, from the checkout root: python3 -I wave-merge.py <machine> "<YYYY-MM-DD HH:MM>" <folder>"""
import collections,glob,json,os,subprocess,sys,time
S="/Users/Shared/semio-store/v1/";O=sys.argv[1];t0=time.mktime(time.strptime(sys.argv[2],"%Y-%m-%d %H:%M"));F=sys.argv[3];E=collections.defaultdict(list);W=set()
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    if o==O and os.path.getmtime(f)>t0:
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"hlc":"');
            if '"put"' in l and l[i+7:i+20].isdigit() and int(l[i+7:i+20])/1000>t0:
                e=json.loads(l)
                if not e.get("base"):W.add(e["path"])
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"')
        if l[i+8:l.find('"',i+8)] in W and '"put"' in l:
            try:e=json.loads(l)
            except ValueError:continue
            E[e["path"]].append((e["hlc"],o,e.get("sha256"),e.get("base")))
rd=lambda s:open(f"{S}blobs/{s[:2]}/{s}","rb").read() if s and os.path.isfile(f"{S}blobs/{s[:2]}/{s}") else None;L=lambda b:collections.Counter(x.strip() for x in b.split(b"\n") if x.strip());d=lambda a,b:sum((a-b).values())+sum((b-a).values());n=0
for p in sorted(W):
    h=sorted(E[p]);first=next(r for r in h if r[1]==O and int(r[0][:13])/1000>t0);before=[r for r in h if r[0]<first[0]]
    if not before or before[-1][1]==O:continue
    sent=rd(first[2]);head=rd(before[-1][2]);cand=[(r,rd(r[2])) for r in before[:-1]];cand=[(r,b) for r,b in cand if b is not None];now=h[-1]
    if sent is None or head is None or sent==head:continue
    s=L(sent);best=min(cand,key=lambda c:(d(L(c[1]),s),-int(c[0][0][:13])),default=None);n+=1;q=f"{F}/{n}/";os.makedirs(q,exist_ok=True);live=open(p,"rb").read() if os.path.isfile(p) else b""
    B=best[1] if best else b""
    for k,b in(("head",head),("base",B),("sent",sent),("path",p.encode())):open(q+k,"wb").write(b)
    m=subprocess.run(["git","merge-file","-p","-L","head","-L","base","-L","sent",q+"head",q+"base",q+"sent"],capture_output=True);open(q+"merged","wb").write(m.stdout);g=L(m.stdout)
    twice=[]
    if p.endswith(".json") and not m.returncode:
        def pairs(x):
            k=[a for a,_ in x];twice.extend(sorted({a for a in k if k.count(a)>1}));return dict(x)
        try:json.loads(m.stdout,object_pairs_hook=pairs)
        except ValueError as e:twice.append("NOT JSON: "+str(e)[:60])
    if twice:print("   DOUBLE KEYS after a clean merge:",twice)
    print(f"{n:>2} conflicts {m.returncode} | sent {time.strftime('%T',time.localtime(int(first[0][:13])/1000))}, live {'= sent' if live==sent else 'has moved on, last by '+now[1]} | head {before[-1][1]} | base {best[0][1]+' '+time.strftime('%d. %T',time.localtime(int(best[0][0][:13])/1000)) if best else 'none'}, {O} changed {d(L(B),s)} lines, head {d(L(B),L(head))} | merged brings back {sum((g-L(live)).values())} | {p[-92:]}")
