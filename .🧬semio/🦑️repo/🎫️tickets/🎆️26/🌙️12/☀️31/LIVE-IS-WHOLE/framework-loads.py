"""🧱️ Lands two files on the coordinating session's word (31 December, 20:11): the author's manifest of replication's causal core (g1-m16, e655213d, read again, five quiet minutes) and the framework's lock Cargo makes over it; own texts of the lock by own-locks.py; then cargo metadata --locked --offline over live as proof. Usage, from the checkout root: python3 -I framework-loads.py"""
import base64,glob,hashlib,importlib.util as iu,json,os,shutil,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");S=H+"framework-loads-stage";T=H+"framework-lock-CHECK-stage";P="🧰️framework/🔨️modules/📡️replication/🔗️causal/🧬️core/📦️packages/🦀️rust/Cargo.toml";L="🧰️framework/Cargo.lock";K=os.path.abspath(".cache/f/lock-watch");say=lambda *a:print(time.strftime("%T"),*a,flush=True);sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def book(d,b,**k):json.dump({"version":1,"id":os.path.basename(d)[:-6],"lane":"agent","title":"the framework's workspace loads again: the manifest of a crate its list names, and the lock","after":[],"deletes":[],"bases":b,**k},open(d+"/stage.json","w"),ensure_ascii=False,indent=1)
def read():
    r=next((x for x in(m.read("g1-m16",[P],timeout=30) for _ in range(5)) if x),None) or sys.exit("g1-m16 gives no clean answer");q=r[P]
    if q.get("sha256","")[:8]!="e655213d" or time.time()-q["mtimeMs"]/1000<300:sys.exit("the author's manifest is another one or too young: "+str(q.get("sha256"))[:8])
    return base64.b64decode(q["base64"])
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
for turn in range(4):
    for d in(S,T):shutil.rmtree(d,ignore_errors=True)
    new=not os.path.isfile(P);os.makedirs(S+"/tree/"+os.path.dirname(P));B={}
    if new:open(S+"/tree/"+P,"wb").write(read());B[P]=None
    book(S,B);old=sha(L)
    r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":["🧰️framework"],"overlay":S,"keep":K+"/union-framework","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
    if r.returncode:sys.exit(r.stderr[-400:])
    w,v,d,l,o=json.loads(r.stdout.strip().split("\n")[-1])[0];say("framework:",v,d[:500],o[:3])
    if v!="fits" or o:sys.exit(1)
    k={}
    if hashlib.sha256(l.encode()).hexdigest()!=old:
        for d in(S,T):os.makedirs(d+"/tree/🧰️framework",exist_ok=True);open(d+"/tree/"+L,"w").write(l)
        B[L]=old;book(T,{L:old});c=subprocess.run([sys.executable,"-I",D+"/check-locks.py",os.path.basename(T)],capture_output=True,text=True).stdout.strip().split("\n")[-1];say(c)
        if not c.endswith("| OK"):sys.exit("goes to the coordinating session")
        q=subprocess.run([sys.executable,"-I",D+"/own-locks.py",os.path.basename(T)],capture_output=True,text=True);say((q.stdout+q.stderr).strip()[-700:])
        if q.returncode:sys.exit("an own text is not covered")
        J=json.load(open(T+"/stage.json"));k={x:J[x] for x in("ownTextsAllowed","ownTextsReason") if x in J}
    if not B:say("nothing to land");break
    book(S,B,**k)
    if new:read()
    if sha(L)!=old:say("the lock moved, again");continue
    r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],os.path.basename(S),"--write"],capture_output=True,text=True);t=(r.stdout+r.stderr).strip()
    if all(sha(p)==sha(S+"/tree/"+p) for p in B):say("LANDED",list(B));break
    say(t[-700:])
    if "STOP: a machine holds" in t:sys.exit("an own text that is not covered")
else:sys.exit("not landed in four turns")
B=open(D+"/🗑️generated/toolchain").read().strip();h="/private/tmp/claude-501/s/660433929186/scratchpad/home-online"
for home in(h,K+"/union-framework"):
    r=subprocess.run([B+"/cargo","metadata","--locked","--offline","--format-version","1","--manifest-path",os.path.abspath("🧰️framework/Cargo.toml")],cwd="/private/tmp",env={"PATH":"/usr/bin:/bin","HOME":h,"CARGO_HOME":home,"RUSTC":B+"/rustc"},capture_output=True,text=True)
    if not r.returncode:say("PROOF: cargo metadata --locked --offline over live, exit 0,",len(json.loads(r.stdout)["workspace_members"]),"members");break
    say("proof not given:",r.stderr.strip()[-300:])
