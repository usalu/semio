"""🧲️ Finds every crate that a manifest on live names and that is not on live, fetches its Cargo.toml from the machine that works on it (and src/lib.rs where the manifest names no library file, since Cargo refuses a crate without a target), looks again over the result until nothing named is missing, then lets Cargo judge the named workspaces over it and adds their locks. All bytes are the author's; a file younger than five minutes stops the run (two minutes on 31 December from 19:50 on, word of the coordinating session, 19:23, because the hub is closed for everybody). WITH_STAGE=<stage,…> in the environment takes the files of agreed stages along. Lands nothing. Usage, from the checkout root: python3 -I bring-absent.py <stage> <workspace,workspace> <text in the path>=<machine>…"""
import base64,glob,hashlib,importlib.util as iu,json,os,posixpath,re,shutil,subprocess,sys,time
sys.dont_write_bytecode=True;D=os.path.dirname(os.path.abspath(__file__));s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
name,W,OF=sys.argv[1],sys.argv[2].split(","),[a.rsplit("=",1) for a in sys.argv[3:]];S=os.path.expanduser("~/.local/share/semio/")+name;K=os.path.abspath(".cache/f/lock-watch");sha=lambda b:hashlib.sha256(b).hexdigest();say=lambda *a:print(time.strftime("%T"),*a,flush=True)
shutil.rmtree(S,ignore_errors=True);bases={};os.makedirs(S+"/tree")
WITH=[f for f in os.environ.get("WITH_STAGE","").split(",") if f]
def put(p,b,base):os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"wb").write(b);bases[p]=base
def book():json.dump({"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":"new crates that manifests on live name, with the locks that go with them","after":[],"deletes":[],"bases":bases},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
def fetch(paths):
    for x,M in OF:
        P=[p for p in paths if x in p and p not in bases]
        if not P:continue
        for t in range(3):
            r=m.read(M,P,timeout=40)
            if r:break
            time.sleep(8)
        else:sys.exit(M+" gives no clean answer")
        for p in P:
            if "base64" not in r[p]:sys.exit(f"{M} does not hold {p}")
            age=time.time()-r[p]["mtimeMs"]/1000
            if age<(120 if time.time()>=1798743000 else 300):sys.exit(f"{M} wrote it {age:.0f} s ago: {p}")
            b=base64.b64decode(r[p]["base64"]);assert sha(b)==r[p]["sha256"];put(p,b,None);say(M,sha(b)[:8],time.strftime("%T",time.localtime(r[p]["mtimeMs"]/1000)),p[-90:])
    left=[p for p in paths if p not in bases];left and sys.exit("no machine named for "+str(left))
for f in WITH:
    F=os.path.expanduser("~/.local/share/semio/")+f
    for p,o in json.load(open(F+"/stage.json"))["bases"].items():
        now=sha(open(p,"rb").read()) if os.path.isfile(p) else None;x=open(F+"/tree/"+p,"rb").read()
        if now==sha(x):continue
        if now!=o:sys.exit("live has moved under "+f+": "+p)
        put(p,x,o);say("from",f,sha(x)[:8],p)
for turn in range(6):
    book();L=subprocess.run([sys.executable,"-I",D+"/absent-paths.py","--stage="+S],capture_output=True,text=True).stdout.split("\n")
    need=sorted({posixpath.normpath(posixpath.join(posixpath.dirname(a.split(" ",1)[1]),b))+"/Cargo.toml" for l in L if " -> " in l for a,b in[l.split(" -> ")]})
    if not need:break
    if turn and all(p in bases for p in need):sys.exit("absent-paths.py does not see the stage")
    fetch(need);fetch([posixpath.dirname(p)+"/src/lib.rs" for p in need if not re.search(r'(?m)^path *= *"[^"]*\.rs"',open(S+"/tree/"+p,encoding="utf8").read()) and not os.path.exists(posixpath.dirname(p)+"/src/lib.rs")])
book();say(len(bases),"files; asking Cargo about",len(W),"workspaces");old={w:sha(open(w+"/Cargo.lock","rb").read()) for w in W}
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
q=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":W,"overlay":S,"keep":K+"/union-new-crates","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True,timeout=1800)
if q.returncode:sys.exit(q.stderr[-500:])
for w,v,d,l,o in json.loads(q.stdout.strip().split("\n")[-1]):
    say(w[-50:],v,d[:600],"outside:",o[:4])
    if v=="fits" and not o and sha(l.encode())!=old[w]:put(w+"/Cargo.lock",l.encode(),old[w]);print("  its lock goes along")
book()
