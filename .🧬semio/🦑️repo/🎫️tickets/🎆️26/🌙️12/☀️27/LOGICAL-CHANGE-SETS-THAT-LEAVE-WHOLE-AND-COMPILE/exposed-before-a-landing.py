#!/usr/bin/env python3
"""🛡️ exposed-before-a-landing.py <stage> [<stage>...]: would a landing take own unsent lines away on a Mac?

Asks every Mac for the files of the stages. A text that some journal knows is an old version, not own work. Where a Mac holds another text, it looks for a copy of it in the shared store: with a copy the sync of today takes the arriving version whole (base-trial.py, case 6), without one it joins what does not exclude each other. EXCEPT on a Mac that only receives (`publishGround` in its attestation is not `ok`, or no fresh attestation): there every own text is replaced whole, also without a copy (lock-join-trial-3.py, 1 January 2027, 06:57). Secures every such text. Reads the Macs only. `EXPOSED_ONLY` names the Macs to ask, for fast-landings' looks: those that send (coordinating session, 2 January 2027, 05:20). Exit 0: nobody exposed, every running Mac answered. 1: somebody is. 2: NOT COMPLETE, a running Mac gave no answer or a file is not known; that is no yes."""
import base64,glob,re,concurrent.futures as C,hashlib,json,os,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/");os.chdir("/Users/ueli/Documents/semio");B="/Users/Shared/semio-store/v1/blobs/";h=lambda b:hashlib.sha256(b).hexdigest();new={};MUST={"g1-m02","g1-m03","g1-m06","g1-m08","g1-m17","g1-m20","g1-m22"}
for s in sys.argv[1:]:
    for p in json.load(open(H+s+"/stage.json",encoding="utf8"))["bases"]:f=H+s+"/tree/"+p;new.setdefault(p,set()).add(h(open(f,"rb").read()) if os.path.isfile(f) else None)
if not new:print(__doc__);sys.exit(2)
P=sorted(new);live={p:h(open(p,"rb").read()) if os.path.isfile(p) else None for p in P}
D=sorted({os.path.dirname(p) for p in P});size={p:{os.path.getsize(f) for f in [p]+[H+x+"/tree/"+p for x in sys.argv[1:]] if os.path.isfile(f)} for p in P};SMALL=100_000
def call(m,verb,body):r=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--language=en","--input="+json.dumps(body,ensure_ascii=False)],capture_output=True,text=True,timeout=90).stdout;return json.loads(r[r.index("{"):])["result"]
def ask(m):
    """📏️ One listing first; then it reads what has another size, and small files of the same size, in portions below the limits of a call (3 MB together, 1 MB a file)."""
    try:
        have,g={},{}
        for i in range(0,len(D),60):
            r=call(m,"listing",{"dirs":D[i:i+60]});rows=r["rows"]
            if len(rows)!=len(D[i:i+60]) or r.get("truncated") or r.get("rest"):return m,None
            for w in rows:
                if w.get("error")=="missing":continue
                if w.get("error") or not isinstance(w.get("entries"),list):return m,None
                for e in w.get("entries") or []:have[(w["dir"]+"/" if w["dir"] not in("",".") else "")+e[0]]=e[2]
        todo,part,total=[],[],0
        for p in P:
            if p not in have:g[p]="missing"
            elif have[p]>1048576:g[p]="same size" if have[p] in size[p] else "own size, too large to read"
            elif have[p] in size[p] and have[p]>SMALL:g[p]="same size"
            else:todo.append(p)
        def read(part):
            if part:
                x=call(m,"read",{"paths":part})
                for f in x.get("files") or x.get("rows"):g[f["path"]]=base64.b64decode(f["base64"]) if f.get("base64") is not None else str(f.get("error"))
        for p in todo:
            if part and (total+have[p]>2_500_000 or len(part)>=100):read(part);part,total=[],0
            part.append(p);total+=have[p]
        read(part);return m,g if set(g)==set(P) else None
    except Exception:return m,None
def only_receives(m):
    try:d=json.load(open(f"/Users/Shared/semio-store/v1/origins/{m}/attest.json",encoding="utf8"));return d.get("publishGround")!="ok" or time.time()*1000-d["wallMs"]>1800000
    except Exception:return True
ONLY=[m for m in os.environ.get("EXPOSED_ONLY","").split(",") if re.fullmatch(r"g1-m\d\d",m)];silent=[];bad=unknown=same=0;found=[]
with C.ThreadPoolExecutor(4) as e:
    for m,g in e.map(ask,ONLY or ["g1-m%02d"%i for i in range(1,23)]):
        if g is None:silent.append(m);continue
        for p in P:
            b=g[p]
            if isinstance(b,str):
                if b=="same size":same+=1
                elif b not in("missing","absent"):unknown+=1;print("NOT KNOWN",m,b,p[-90:])
                continue
            s=h(b)
            if s==live[p] or s in new[p]:continue
            d=H+"own-texts-secured/"+m+"/";os.makedirs(d,exist_ok=True)
            if not os.path.exists(d+s):open(d+s,"wb").write(b);open(d+s+".path","w",encoding="utf8").write(p)
            found.append((m,s,p,os.path.exists(B+s[:2]+"/"+s),live[p] is None))
sent=set();W={f[1].encode() for f in found};R=re.compile(rb'"sha256":"([0-9a-f]{64})"')
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if W else []:
    for l in open(g,"rb"):sent|={x.decode() for x in R.findall(l) if x in W}
for m,s,p,c,n in found:
    own=s not in sent;o=only_receives(m);bad+=own and (c or n or o);print("old version, sent before" if not own else "EXPOSED, own lines would go" if c else "EXPOSED, this Mac only receives: own text replaced whole" if o else "NEW FILE BY TWO, one would go" if n else "own lines, joined where they do not exclude each other",m,s[:12],p[-90:])
def reports(m):
    try:return time.time()*1000-json.load(open(f"/Users/Shared/semio-store/v1/origins/{m}/attest.json",encoding="utf8"))["wallMs"]<1800000
    except Exception:return False
open_=[m for m in silent if m in MUST or reports(m)];print(time.strftime("%d.%m %T"),f"asked {len(ONLY) or 22}, answered {(len(ONLY) or 22)-len(silent)}; no answer:",", ".join(silent) or "nobody",f"| over {SMALL:,} bytes with the size of live or the stage, NOT read: {same}")
print("SOMEBODY IS EXPOSED" if bad else f"NOT COMPLETE, THIS IS NO YES: silent though running: {', '.join(open_) or 'nobody'}; files not known: {unknown}" if open_ or unknown else "nobody exposed");sys.exit(1 if bad else 2 if open_ or unknown else 0)
