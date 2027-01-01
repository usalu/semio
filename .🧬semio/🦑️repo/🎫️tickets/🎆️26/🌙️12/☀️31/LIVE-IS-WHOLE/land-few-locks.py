"""🔐️ Makes the locks of a few named workspaces anew from live as it is, and lands them as one stage of nothing but Cargo.lock: Cargo completes and accepts them, check-locks.py must say OK, own-locks.py judges own texts of other machines, no reached manifest younger than two minutes, every base still live's, no slow Mac publishing above 120 s or with 200 files waiting (--closed-workspace passes this one check, for a workspace that does not load). Usage, from the checkout root: python3 -I land-few-locks.py <stage> <workspace…> [--dry-run] [--closed-workspace]"""
import glob,hashlib,json,os,shutil,subprocess,sys,time
A=[a for a in sys.argv[1:] if not a.startswith("--")];name,W=A[0],A[1:];D=os.path.dirname(os.path.abspath(__file__));K=os.path.abspath(".cache/f/lock-watch");S=os.path.expanduser("~/.local/share/semio/")+name;say=lambda *a:print(time.strftime("%T"),*a,flush=True);sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();lock=lambda w:"Cargo.lock" if w=="." else w+"/Cargo.lock"
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock])))'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+"/tree");start={lock(w):sha(lock(w)) for w in W};J={"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":"locks","after":[],"deletes":[],"bases":{}};save=lambda:json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);save()
q={"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":W,"overlay":S,"keep":K+"/landing-ask","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]}
r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps(q)},capture_output=True,text=True)
if r.returncode:sys.exit(r.stderr[-500:])
for w,v,d,l in json.loads(r.stdout.strip().split("\n")[-1]):
    if v!="fits":sys.exit(f"{w}: {v} {d[:300]}")
    if l==open(lock(w),encoding="utf8").read():say(w,"fits already");continue
    p=S+"/tree/"+lock(w);os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w",encoding="utf8",newline="").write(l);J["bases"][lock(w)]=start[lock(w)]
if not J["bases"]:sys.exit(0)
J["title"]=f"{len(J['bases'])} Cargo.lock files follow their manifests, completed and accepted by Cargo";save()
c=subprocess.run([sys.executable,"-I",D+"/check-locks.py",name],capture_output=True,text=True).stdout.strip().split("\n")[-1];say(c)
if not c.endswith("| OK"):sys.exit("goes to the coordinating session")
o=subprocess.run([sys.executable,"-I",D+"/own-locks.py",name],capture_output=True,text=True);say("own-locks.py:",(o.stdout+o.stderr).strip()[-900:])
if o.returncode:sys.exit(1)
B=json.load(open(S+"/stage.json"))["bases"]
I=json.load(open(K+"/inventory.json"));near={I["paths"][n] for w in W for n in I["reach"].get("" if w=="." and "" in I["reach"] else w,range(len(I["paths"]))) if n>=0}|{x.replace("Cargo.lock","Cargo.toml") for x in B}
young=[p for p in near if p.endswith("Cargo.toml") and os.path.isfile(p) and time.time()-os.path.getmtime(p)<120];moved=[p for p,b in B.items() if sha(p)!=b]
if young or moved:sys.exit(f"not landed: young {young[:4]} moved {moved}")
if "--dry-run" in sys.argv:sys.exit(0)
slow=json.load(open(os.path.expanduser("~/.local/share/semio/slow-rounds.json")));late=[m for m,v in slow["rounds"].items() if sorted([x["publish"] for x in v[-3:]])[len(v[-3:])//2]>120];full=[m for m in("g1-m15","g1-m18","g1-m21") if json.load(open(f"/Users/Shared/semio-store/v1/origins/{m}/attest.json"))["queue"]["checkout"]>=200]
if (late or full or time.time()-slow["at"]>180) and "--closed-workspace" not in sys.argv:sys.exit(f"not landed: publishes slower than 120 s {late}, 200 or more waiting {full}, or no fresh record")
r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],name,"--write"],capture_output=True,text=True);done=[p for p in B if sha(p)==sha(S+"/tree/"+p)]
say("LANDED",len(done),"of",len(B),done);len(done)<len(B) and say((r.stdout+r.stderr).strip()[-700:]);sys.exit(len(done)<len(B))
