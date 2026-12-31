"""🔐️ Asks the lock correction module of live about the workspaces the watcher holds as misfits (or the ones named), one call each with the hub first, and lays a stage with the locks Cargo accepted; a lock whose base has moved since is left out. Usage, from the checkout root: python3 -I locks-now.py <stage name> [workspace…]"""
import hashlib,json,os,subprocess,sys,time
R=os.getcwd();K=R+"/.cache/f/lock-watch";S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1];sha=lambda b:hashlib.sha256(b).hexdigest()
if os.path.exists(S):sys.exit("the stage exists already: "+S)
W=sys.argv[2:] or sorted(json.load(open(K+"/state.json"))["workspaces"],key=lambda w:(w!="🌎️hub",w));M=os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts")
code='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,...q.overlay?{overlay:q.overlay}:{},keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
bases={};began=time.time()
for w in W:
    p=w+"/Cargo.lock";old=open(p,"rb").read();t=time.time()
    r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",code],env={**os.environ,"LOCK_ASK":json.dumps({"module":M,"root":R,"workspaces":[w],"keep":K+"/union-by-hand","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True,timeout=900)
    if r.returncode:print(time.strftime("%T"),w[-60:],"FAILED",r.stderr[-300:],flush=True);continue
    f,v,d,l,o=json.loads(r.stdout.strip().split("\n")[-1])[0];new=l.encode();same=open(p,"rb").read()==old
    print(time.strftime("%T"),w[-60:],v,d[:160],f"{time.time()-t:.0f}s","" if same else "BASE MOVED",flush=True)
    if v=="fits" and not o and new and new!=old and same:
        q=S+"/tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(new);bases[p]=sha(old)
if bases:
    json.dump({"version":1,"id":sys.argv[1][:-6] if sys.argv[1].endswith("-stage") else sys.argv[1],"lane":"agent","title":f"{len(bases)} Cargo.lock files follow their manifests, completed and accepted by Cargo","after":[],"deletes":[],"bases":bases},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"locks in",S,f"{time.time()-began:.0f}s")
