"""🔏️ Lands the lock watcher's stage by itself, under the coordinating session's conditions of 31 December, 17:38, and only if all of them hold: nothing but Cargo.lock files, no deletion, no new file; check-locks.py says OK (no outside package added, removed or changed); every base is still live's; no manifest anywhere has arrived in the last two minutes that reaches these workspaces (taken strictly: no Cargo.toml of the product at all); Cargo accepts each lock over live as it is now. Then apply-stage.py --write, and the locks are compared with live. Usage, from the checkout root: python3 -I land-locks.py <stage> [--dry-run]; exit 0 landed, 1 not (reason in the last line)."""
import glob,hashlib,json,os,subprocess,sys,time
s=sys.argv[1];dry="--dry-run" in sys.argv;D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")+s;no=lambda w:(print(time.strftime("%T"),"NOT LANDED:",w),sys.exit(1));sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
J=json.load(open(S+"/stage.json"));B=J["bases"]
if not B or J.get("deletes") or any(os.path.basename(p)!="Cargo.lock" or not b for p,b in B.items()):no("holds more than changed Cargo.lock files")
r=subprocess.run([sys.executable,"-I",D+"/check-locks.py",s],capture_output=True,text=True);print(r.stdout.strip());r.returncode and no("check-locks.py: goes to the coordinating session")
def quiet():
    now=time.time()
    for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if now-os.path.getmtime(f)>120:continue
        for l in open(f,encoding="utf8",errors="replace"):
            if "Cargo.toml" in l:
                q=json.loads(l)
                if os.path.basename(q["path"])=="Cargo.toml" and not q["path"].startswith(".🧬") and now-int(q["hlc"].split("-")[0])/1000<120:return q["path"]
    return None
def fits():return [p for p in B if sha(p)!=B[p]]
fits() and no("live has moved: "+", ".join(fits()));quiet() and no("a manifest is younger than two minutes: "+quiet())
T=glob.glob(os.path.expanduser("~/.rustup/toolchains/")+next(l.split('"')[1] for l in open("rust-toolchain.toml") if l.startswith("channel"))+"-*/bin")[0]
import tempfile
for h in(os.path.join(os.getcwd(),".cache/f/lock-watch"),):
    code='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,...q.overlay?{overlay:q.overlay}:{},keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
    r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",code],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":[os.path.dirname(p) for p in B],"overlay":S,"keep":h+"/union-by-hand","homes":[os.path.expanduser("~/.cargo"),h+"/fetched"]})},capture_output=True,text=True,timeout=1500)
    if r.returncode:no("Cargo could not be asked: "+r.stderr[-300:])
    A=json.loads(r.stdout.strip().split("\n")[-1]);bad=[(w,v,d[:120]) for w,v,d,t,o in A if o or v!="fits" or t!=open(S+"/tree/"+os.path.join(w,"Cargo.lock"),encoding="utf8").read()];bad and no("Cargo wants another text or refuses: "+str(bad[:3]))
fits() and no("live has moved while Cargo was asked");quiet() and no("a manifest arrived while Cargo was asked: "+quiet())
if dry:print("all conditions hold, dry run");sys.exit(0)
r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],s,"--write"],capture_output=True,text=True);print((r.stdout+r.stderr).strip()[-600:])
left=[p for p in B if sha(p)!=sha(S+"/tree/"+p)];left and no("apply-stage.py did not land: "+", ".join(left));print(time.strftime("%T"),"LANDED",len(B),"locks:",", ".join(os.path.dirname(p) for p in B))
