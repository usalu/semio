"""🧱️ Finds sendings that name the newest text as their base but were built on an OLDER one, so lines of somebody else go without a warning (case of 31 December, 17:17:09). Reads the journals and the store only.
Judged: a put whose base is the head of another machine sent within the last --window hours (6), a text file below 1 MiB. Gone: lines the base had added over the older text, that the new text lacks. Rings when at least --least (8) such lines are gone, at least 80 % of what the base had added over that older text, and the new text keeps or adds something of its own.
python3 -I built-on-older.py --days=7 | --watch=<hours> [--store=<store>]"""
import collections,glob,json,os,sys,time
arg=lambda k,d=None:next((a.split("=",1)[1] for a in sys.argv if a.startswith(f"--{k}=")),d)
S=arg("store","/Users/Shared/semio-store").rstrip("/")+"/v1/";LEAST=int(arg("least",8));WINDOW=float(arg("window",6))*3600e3;H=collections.defaultdict(list);at={}
def text(s):
    try:
        p=f"{S}blobs/{s[:2]}/{s}"
        if os.path.getsize(p)>1<<20:return None
        b=open(p,"rb").read();return None if b"\0" in b[:4000] else collections.Counter(l.strip() for l in b.split(b"\n") if len(l.strip())>3)
    except (OSError,TypeError):return None
def judge(p,e):
    V=H[p];b=e.get("base")
    if not b or e.get("operation")!="put" or b==e["sha256"]:return
    i=next((k for k in range(len(V)-1,-1,-1) if V[k][1]==b),None)
    if i is None or V[i][2]==e["hlc"][21:] or int(e["hlc"][:13])-V[i][0]>WINDOW:return
    new,base=text(e["sha256"]),text(b)
    if new is None or base is None:return
    for k in range(i-1,max(-1,i-7),-1):
        old=V[k][1] and text(V[k][1])
        if not old or V[k][1]==b:continue
        added=base-old;n=sum(added.values())
        if n<LEAST:continue
        gone=sum((added-new).values());dropped=old-base;back=sum((dropped&(new-base)).values())
        if gone>=LEAST and gone>=0.8*n and sum((new-old).values())+sum((old-new).values())<sum((new-base).values())+sum((base-new).values()):
            return f'{time.strftime("%d.%m. %T",time.localtime(int(e["hlc"][:13])/1000))} {e["hlc"][21:]} took {gone} of {n} lines that {V[i][2]} had added {time.strftime("%T",time.localtime(V[i][0]/1000))}, {back} older ones came back | base {b[:8]}, built on {V[k][1][:8]}, sent {e["sha256"][:8]} | {p}'
def read(first,since):
    E=[]
    for f in glob.glob(S+"origins/*/segments/[0-9]*.jsonl"):
        try:
            z=os.path.getsize(f)
            if z<=at.get(f,0):continue
            with open(f,"rb") as h:h.seek(at.get(f,0));b=h.read();cut=b.rfind(b"\n")+1
        except OSError:continue
        at[f]=at.get(f,0)+cut
        for l in b[:cut].split(b"\n"):
            if b'"path":".' in l and b'"path":".\xf0' not in l:continue
            try:e=json.loads(l)
            except ValueError:continue
            if e.get("path") and e.get("hlc"):E.append(e)
    n=0
    for e in sorted(E,key=lambda e:e["hlc"]):
        r=judge(e["path"],e) if int(e["hlc"][:13])>=since else None
        if r:n+=1;print(r,flush=True)
        H[e["path"]].append((int(e["hlc"][:13]),e.get("sha256"),e["hlc"][21:]))
    return n
if arg("watch"):
    now=time.time()*1000;read(True,now);print(time.strftime("%T"),"watching",len(H),"files",flush=True);end=time.time()+float(arg("watch"))*3600
    while time.time()<end:time.sleep(20);read(False,now)
else:print(read(True,(time.time()-float(arg("days",7))*86400)*1000),"cases in",arg("days",7),"days")
