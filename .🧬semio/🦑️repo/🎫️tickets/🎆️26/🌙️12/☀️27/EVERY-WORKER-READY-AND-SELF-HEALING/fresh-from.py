"""Saves what somebody works on right now on a machine that does not send: the folders of its own journal entries of the last two days with those subfolders that live does not have, and in them every file changed since a time whose text the store does not have. Usage: fresh-from.py <machine> <since, HH:MM today or "YYYY-MM-DD HH:MM"> [--every=<minutes>]. Writes to ~/.local/share/semio/<machine>-fresh-2026-12-28 with index.json (path, sha256, changed, state against live). Reading only; names that look like secrets are named and left."""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
M=sys.argv[1];os.chdir("/Users/ueli/Documents/semio");since=time.mktime(time.strptime(sys.argv[2] if " " in sys.argv[2] else time.strftime("%Y-%m-%d ")+sys.argv[2],"%Y-%m-%d %H:%M"))*1000;every=next((int(x.split("=")[1]) for x in sys.argv if x.startswith("--every=")),0)
D=os.path.expanduser("~/.local/share/semio/")+M[3:]+"-fresh-2026-12-28/";O="/Users/Shared/semio-store/v1/";os.makedirs(D+"by-sha",exist_ok=True)
sec=re.compile(r"(^|/)(\.env[^/]*|[^/]*\.(pem|key|p12|sqlite[^/]*)|[^/]*(secret|password|credential)[^/]*)$",re.I);skip={".git",".cache","node_modules","🗑️generated","🤖️generated","dist","📤️dist","target","⚡️cache","__pycache__"}
def mesh(v,q):
    for _ in range(6):
        try:
            o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",M,v,"--json","--language=en","--input=-"],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=400,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode();return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
        except Exception: time.sleep(8)
    raise SystemExit(f"{M} {v}: no answer")
while True:
    dirs=set();own={}
    for s in glob.glob(O+"origins/"+M+"/segments/*.jsonl"):
        if "/._" in s: continue
        for l in open(s,encoding="utf-8",errors="replace"):
            try: j=json.loads(l);t=int(j["hlc"].split("-")[0])
            except Exception: continue
            if t>time.time()*1000-2*864e5 and "path" in j and not set(j["path"].split("/"))&skip: dirs.add(os.path.dirname(j["path"]));own[j["path"]]=j.get("sha256")
    todo=sorted(d for d in dirs if d);seen=set();F={}
    while todo:
        part=todo[:300];print(time.strftime("%T"),M,"folders left",len(todo),"fresh files",len(F),flush=True);r=mesh("listing",{"dirs":part});done={x["dir"] for x in r["rows"]};seen|=done
        for x in r["rows"]:
            for n,k,z,t in x.get("entries") or []:
                p=x["dir"]+"/"+n
                if k=="d" and n not in skip and p not in seen and p not in dirs and not os.path.isdir(p): dirs.add(p);todo.append(p)
                elif k=="f" and t>=since: F[p]=(z,t)
        rest=[d for d in todo if d not in seen];
        if not done: rest=rest[1:]
        todo=rest
    I=json.load(open(D+"index.json")) if os.path.exists(D+"index.json") else {};L=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
    ask=[p for p,(z,t) in F.items() if I.get(p,{}).get("mtimeMs")!=t and z<=1048576 and not sec.search(p)];new=0;left=[p for p,(z,t) in F.items() if z>1048576 or sec.search(p)]
    while ask:
        part=[];b=0
        while ask and len(part)<120 and b+F[ask[0]][0]<2.2e6: b+=F[ask[0]][0];part.append(ask.pop(0))
        for x in mesh("read",{"paths":part})["rows"]:
            if x.get("base64") is None: continue
            c=base64.b64decode(x["base64"]);h=hashlib.sha256(c).hexdigest();p=x["path"];l=L(p);k="same as live" if h==l else "in the store" if os.path.exists(O+"blobs/"+h[:2]+"/"+h) else "ONLY THERE, new" if l is None else "ONLY THERE, changed"
            if k.startswith("ONLY") and not os.path.exists(D+"by-sha/"+h): open(D+"by-sha/"+h,"wb").write(c);new+=1
            I[p]={"sha256":h,"bytes":len(c),"mtimeMs":F[p][1],"state":k,"live":l,"lastSent":own.get(p)}
    json.dump(I,open(D+"index.json","w"),ensure_ascii=False,indent=1);S={}
    for v in I.values(): S[v["state"]]=S.get(v["state"],0)+1
    print(time.strftime("%T"),"BACKUP",M,"fresh: folders",len(seen),"changed since",sys.argv[2],len(F),S,"newly saved",new,"left out",left[:5],flush=True)
    if not every: break
    try:
        if json.load(open(O+"origins/"+M+"/attest.json")).get("publishGround")=="ok": print(time.strftime("%T"),"BACKUP",M,"sends again, ended",flush=True);break
    except Exception: pass
    time.sleep(every*60)
