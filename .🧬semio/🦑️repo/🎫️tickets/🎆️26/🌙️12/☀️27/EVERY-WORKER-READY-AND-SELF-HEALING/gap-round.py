"""One round against the gaps of live: Rust files it declares and files its TypeScript imports, published in the last days but missing, are fetched from the worker that sent the declaring file, together with what they declare or import themselves; all machines are asked once for every path, every other version is saved, paths ever deleted in git are left out. Writes `gaps-<HHMM>-stage` (new files only) and says per rival which rule decided. Changes nothing on live or on a worker. Arguments: days back, list of tool files."""
import base64,collections,hashlib,json,os,re,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
T=os.path.dirname(os.path.abspath(__file__));root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");os.chdir(root);os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
join=lambda p,q:os.path.normpath(os.path.join(os.path.dirname(p),q));sha=lambda b:hashlib.sha256(b).hexdigest();MACHINES=[f"g1-m{i:02}" for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)];tools=set(open(sys.argv[2],encoding="utf-8").read().split("\n"))
fine=lambda p:not os.path.isabs(p) and not p.startswith(("..",".🧬semio","Users","\\")) and "\\u" not in p and "/Users/" not in p and not re.search(r"/(dist|📤️dist|wasm|generated|🤖️generated|target)/",p) and re.search(r"\.(rs|[cm]?[jt]sx?|json|css|svg|xlsx|tsv|csv|png|jpe?g|txt|semio|epw|toml|bin|wgsl|glb|obj|xml|html|md)$",p) is not None
gaps={};by={}
out=subprocess.run([sys.executable,"-I",T+"/declared-rust-missing.py",sys.argv[1]],capture_output=True,text=True).stdout.split("\n")
for i,l in enumerate(out):
    if l.startswith(("BUILD","tests")): q=l[7:].strip();x=re.search(r"declared by (.+?) line (\d+) last from (\S+) (\d+ \w+ \d+:\d+)",out[i+1]);gaps[q]=x[3];by[q]=(x[1]+":"+x[2],time.mktime(time.strptime("2026 "+x[4],"%Y %d %b %H:%M"))*1000,x[4])
for r in json.loads(subprocess.run([sys.executable,"-I",T+"/imported-ts-missing.py",sys.argv[1],"--json"],capture_output=True,text=True).stdout): gaps.setdefault(r["path"],r["origin"]);by.setdefault(r["path"],(r["by"]+":"+str(r["line"]),r["sentMs"],time.strftime("%d %b %H:%M",time.localtime(r["sentMs"]/1000))))
book=T+"/open-gaps.json";known=json.load(open(book,encoding="utf-8")) if os.path.exists(book) else {}
L=os.path.normpath(T+"/../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/");lists=(L+"/rust-gaps-open.txt",L+"/rust-gaps-on-live.tsv");skip=set(json.load(open(T+"/false-gaps.json",encoding="utf-8"))) if os.path.exists(T+"/false-gaps.json") else set()
if all(map(os.path.exists,lists)):
    print("list of change-sets from",time.strftime("%d. %H:%M",time.localtime(os.path.getmtime(lists[0]))));names=set(open(lists[0],encoding="utf-8").read().split("\n"))-skip-{""};rows={c[1]:c for c in (l.rstrip("\n").split("\t") for l in open(lists[1],encoding="utf-8")) if len(c)>3 and c[1] in names and not os.path.exists(c[1]) and "\ufffd" not in c[1]}
    w=subprocess.run([sys.executable,"-I",L+"/target-gaps.py"],capture_output=True,text=True);print("targets of manifests:",w.stderr.strip().split("\n")[-1][:200])
    rows.update({c[0]:["target",c[0],c[1],"1"] for c in (l.split("\t") for l in w.stdout.split("\n")) if len(c)==2 and not os.path.exists(c[0]) and c[0] not in skip and "\ufffd" not in c[0]})
    imp={c[2] for c in rows.values()};last={}
    for s in __import__("glob").glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if rows else ():
        if "/._" in s: continue
        for l in open(s,encoding="utf-8",errors="replace"):
            m=re.search(r'"path":"((?:[^"\\]|\\.)*)"',l)
            if m and m[1] in imp and '"operation":"put"' in l:
                ms=int(re.search(r'"hlc":"(\d+)',l)[1])
                if ms>last.get(m[1],(0,))[0]: last[m[1]]=(ms,s.split("/")[6])
    for q,c in rows.items():
        if c[2] in last: ms,o=last[c[2]];gaps.setdefault(q,o);by.setdefault(q,(c[2]+":"+c[3],ms,time.strftime("%d %b %H:%M",time.localtime(ms/1000))))
HELD=("/🔁️replica/🥾️entry/","/🔁️replica/🧷️sidecars/");held=lambda p:any(h in p for h in HELD)
print("start program or sidecar files, not fetched, for the main session:",[p for p in gaps if held(p)])
gaps={p:o for p,o in gaps.items() if not held(p) and fine(p) and by.get(p,("",0,0))[1]>known.get(p,{}).get("sentMs",-1)};held_by={}
for f in __import__("glob").glob(S+"*/stage.json"):
    n=f.split("/")[-2]
    if n.startswith(("OBSOLETE","m22-own-work","gaps-")) or "rollback" in n or time.time()-os.path.getmtime(f)>2*86400: continue
    try: b=json.load(open(f,encoding="utf-8")).get("bases",{})
    except Exception: continue
    held_by.update({q:n for q in gaps if q in b})
print("already in a stage that waits:",sorted((q[-70:],n) for q,n in held_by.items()));gaps={q:o for q,o in gaps.items() if q not in held_by}
print(time.strftime("%T"),"gaps",len(gaps),dict(collections.Counter(gaps.values())),flush=True)
def read(m,P):
    got={}
    for i in range(0,len(P),60):
        for _ in range(3):
            try:
                t=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":P[i:i+60]},ensure_ascii=False).encode(),capture_output=True,timeout=300).stdout.decode(errors="replace");rows=json.loads(t[t.index("{"):])["result"]["rows"]
                if len(rows)!=len(P[i:i+60]): raise ValueError
                for p,x in zip(P[i:i+60],rows):
                    if "sha256" in x: b=base64.b64decode(x["base64"]);assert sha(b)==x["sha256"];got[p]=(b,x["mtimeMs"]/1000)
                break
            except Exception: time.sleep(3)
        else: got["?"]=(b"",0)
    return got
def inner(p,b):
    t=b.decode("utf-8","replace")
    if p.endswith(".rs"): return [join(p,q) for q in re.findall(r'#\[path = "([^"]+\.rs)"\]',t)]
    return [join(p,q) for q in re.findall(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n?]+)["']""",t)] if re.search(r"\.[cm]?[jt]sx?$",p) else []
own,lost={},[]
for o in sorted(set(gaps.values())):
    todo=[p for p in gaps if gaps[p]==o];seen=set(todo);askfrom=[o] if o!="g1-server" else []
    while todo and askfrom:
        r=read(o,todo);nx=[]
        for p in todo:
            if p not in r: lost.append((p,o));continue
            own[p]=(o,*r[p]);nx+=[q for q in inner(p,r[p][0]) if q not in seen and not held(q) and fine(q) and not os.path.exists(q)]
        seen|=set(nx);todo=list(dict.fromkeys(nx))
    if not askfrom: lost+=[(p,o) for p in todo]
P=sorted(set(own)|{p for p,_ in lost});A={}
if P:
    with ThreadPoolExecutor(1) as x: A=dict(x.map(lambda m:(m,read(m,P)),MACHINES))
for p,o in lost:
    v=[(m,*A[m][p]) for m in A if p in A[m]]
    if v and len({sha(x[1]) for x in v})==1: own[p]=v[0]
silent=[m for m in A if "?" in A[m]];name="gaps-"+time.strftime("%H%M");R=S+name+"-rivals/";rival=collections.defaultdict(list)
for p,(o,b,t) in own.items():
    for m in A:
        if p in A[m] and sha(A[m][p][0])!=sha(b): rival[p].append((m,time.strftime("%d. %H:%M",time.localtime(A[m][p][1])),"newer" if A[m][p][1]>t else "older"));f=R+m+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(A[m][p][0])
dead=set(filter(None,subprocess.run(["git","--no-optional-locks","-c","core.quotepath=off","log","--diff-filter=D","--name-only","--format=","--since=2026-11-01","--",*own],capture_output=True,text=True).stdout.split("\n"))) if own else set()
fresh={p for p in own if time.time()-own[p][2]<900}
take={p for p in own if p not in dead and not os.path.exists(p) and p not in tools and p not in fresh}
if fresh: print(time.strftime("%T"),"still being written, left for the next round",[(own[p][0],p[-70:]) for p in sorted(fresh)])
if take:
    for p in take: f=S+name+"-stage/tree/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(own[p][1])
    json.dump({"version":1,"id":name+"-stage","lane":"agent","title":"Files live declares or imports but the workers that wrote them could not publish","bases":{p:None for p in take},"deletes":[]},open(S+name+"-stage/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
if take:
    more=collections.defaultdict(list)
    for p in take:
        x=own[p][1].decode("utf-8","replace")
        for n in set(re.findall(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+)["']""",x))|set(re.findall(r'(?:#\[path\s*=\s*|include(?:_str|_bytes)?!\(\s*)"([^"]+)"',x)):
            q=os.path.normpath(os.path.join(os.path.dirname(p),n))
            if not os.path.exists(q) and q not in take and "replica/🥾️entry" not in q and "🧷️sidecars" not in q: more[own[p][0]].append(q)
    for o,Q in more.items():
        subprocess.run([sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"from-sender.py"),o,name+"-more",*sorted(set(Q))],stdout=subprocess.DEVNULL)
        f=S+name+"-more/";j=json.load(open(f+"stage.json"));k=json.load(open(S+name+"-stage/stage.json"))
        for q in j["bases"]:
            g=S+name+"-stage/tree/"+q;os.makedirs(os.path.dirname(g),exist_ok=True);os.replace(f+"tree/"+q,g);k["bases"][q]=None
        json.dump(k,open(S+name+"-stage/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1);print(time.strftime("%T"),"named by fetched files, from",o,"added",[q[-60:] for q in j["bases"]],"not there",[q[-60:] for q in set(Q)-set(j["bases"])]);__import__("shutil").rmtree(f)
print(time.strftime("%T"),"stage",name+"-stage" if take else "none",len(take),"with a rival",sum(p in rival for p in take),"deleted before",[p[-70:] for p in dead],"tool files left out",[p[-80:] for p in own if p in tools],"no full answer from",silent)
for p in sorted(take): print("  ",own[p][0],time.strftime("%H:%M",time.localtime(own[p][2])),p[-105:],("RIVALS "+str(rival[p])) if p in rival else "")
for p,o in lost:
    if p not in own: known[p]={"by":by.get(p,("inside a fetched file",0,""))[0],"origin":o,"since":by.get(p,("",0,""))[2],"sentMs":by.get(p,("",0,""))[1],"note":known.get(p,{}).get("note","")}
closed=[p for p in known if os.path.exists(p)];known={p:v for p,v in known.items() if p not in closed};json.dump(known,open(book,"w",encoding="utf-8"),ensure_ascii=False,indent=1)
print("closed since the last round",[p[-70:] for p in closed],"open without a source",len(known))
open(T+"/open-gaps.md","w",encoding="utf-8").write("# 🕳️ Gaps of live without a source\n\nWritten by `gap-round.py`. A missing file is asked for again only when its importer is sent anew; a row goes when the file is there. \"No real gap\" are examples inside texts and built files.\n\n| Missing file | Named by | Sender | Since | Note |\n|---|---|---|---|---|\n"+"".join(f"| `{p}` | `{v['by']}` | {v['origin']} | {v['since']} | {v['note']} |\n" for p,v in sorted(known.items(),key=lambda x:(x[1]["note"].startswith("no real gap"),x[0]))))
C=os.path.normpath(T+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE");c=subprocess.run([sys.executable,"-I",C+"/cargo-gaps.py"],capture_output=True,text=True);g=(c.stdout+c.stderr).strip().split("\n");head=next((l for l in g if "missing" in l),"no answer");print("cargo:",head)
if ", 0 missing" not in head:
    rows=[l.split("\t") for l in g if "Cargo.toml" in l]
    for x in rows: print("   missing manifest",x[0][-100:],"named by",(x[1] if len(x)>1 else "")[-60:])
    print(subprocess.run([sys.executable,"-I",C+"/fetch-packages.py"],capture_output=True,text=True).stdout)
