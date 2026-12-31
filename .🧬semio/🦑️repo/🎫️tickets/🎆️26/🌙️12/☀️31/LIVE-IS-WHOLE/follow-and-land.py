"""🧲️ Brings the locks of some workspaces to live while manifests keep arriving, under the coordinating session's conditions of 31 December, 17:38. Again and again until all are done or the time is over: take up to five workspaces of whose manifests (list of the lock watcher) none is younger than two minutes; let Cargo make each lock anew from live; a workspace whose manifests changed meanwhile goes to the back; keep only an answer that fits and changes no outside package; lay the stage; check-locks.py must say OK; own-locks.py applies the rule for own, never sent locks; nothing reached and no base may have changed meanwhile; then apply-stage.py --write with its own checks. A manifest that arrives during apply-stage.py is named afterwards. Usage, from the checkout root: python3 -I follow-and-land.py <stage> <minutes> <workspace…>"""
import glob,hashlib,json,os,shutil,subprocess,sys,time
name,limit,W=sys.argv[1],time.time()+60*float(sys.argv[2]),sys.argv[3:];D=os.path.dirname(os.path.abspath(__file__));K=os.path.abspath(".cache/f/lock-watch");S=os.path.expanduser("~/.local/share/semio/")+name;M=os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts");say=lambda *a:print(time.strftime("%T"),*a,flush=True)
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;tried=0
def reached(W):
    i=json.load(open(K+"/inventory.json"));return sorted({p for w in W for p in map(i["paths"].__getitem__,i["reach"].get(w,[])) if p.endswith("Cargo.toml")}|{w+"/Cargo.toml" for w in W})
def state(W=W):
    P=reached(W);return {p:sha(p) for p in P},max(os.path.getmtime(p) for p in P if os.path.isfile(p))
if not W or any(w not in json.load(open(K+"/inventory.json"))["reach"] for w in W):sys.exit("a workspace is not in the watcher's list")
ALL=list(W);PORTION=6
while time.time()<limit and ALL:
    calm=[w for w in ALL if time.time()-state([w])[1]>=120][:PORTION]
    if not calm:time.sleep(20);continue
    W=calm;own={w:state([w])[0] for w in W}
    tried+=1;bases={w+"/Cargo.lock":sha(w+"/Cargo.lock") for w in W};t=time.time()
    r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":M,"root":os.getcwd(),"workspaces":W,"keep":K+"/union-"+hashlib.sha256(name.encode()).hexdigest()[:8],"homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True,timeout=1800)
    if r.returncode:say("Cargo could not be asked:",r.stderr[-300:]);sys.exit(1)
    A=json.loads(r.stdout.strip().split("\n")[-1]);good={w+"/Cargo.lock":l for w,v,d,l,o in A if v=="fits" and not o and hashlib.sha256(l.encode()).hexdigest()!=bases[w+"/Cargo.lock"]}
    for w,v,d,l,o in A:
        if v!="fits" or o:say("left out:",w[-60:],v,d[:200],o[:3]);ALL.remove(w)
        elif w+"/Cargo.lock" not in good:ALL.remove(w)
    say(f"try {tried}: Cargo made {len(good)} of {len(W)} locks in {time.time()-t:.0f} s")
    for w in W:
        if w+"/Cargo.lock" in good and (state([w])[0]!=own[w] or sha(w+"/Cargo.lock")!=bases[w+"/Cargo.lock"]):good.pop(w+"/Cargo.lock");ALL.remove(w);ALL.append(w);say("changed meanwhile, later again:",w[-60:])
    if not good:continue
    if os.path.exists(S):shutil.rmtree(S)
    for p,l in good.items():os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"w").write(l)
    json.dump({"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":f"{len(good)} Cargo.lock files follow their manifests, completed and accepted by Cargo","after":[],"deletes":[],"bases":{p:bases[p] for p in good}},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
    c=subprocess.run([sys.executable,"-I",D+"/check-locks.py",name],capture_output=True,text=True);say("check-locks.py:",c.stdout.strip().split("\n")[-1])
    if c.returncode or not c.stdout.strip().endswith("| OK"):say("NOT LANDED: goes to the coordinating session");sys.exit(1)
    o=subprocess.run([sys.executable,"-I",D+"/own-locks.py",name],capture_output=True,text=True);say("own-locks.py:",(o.stdout+o.stderr).strip()[-900:])
    keep=set(json.load(open(S+"/stage.json"))["bases"]);gone=[p for p in good if p not in keep]
    for p in gone:good.pop(p);w=os.path.dirname(p);w in ALL and ALL.remove(w);say("waits, an own text is not covered:",p[-70:])
    if o.returncode:
        if good:sys.exit(1)
        continue
    r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],name,"--write"],capture_output=True,text=True);left=[p for p in good if sha(p)!=sha(S+"/tree/"+p)]
    if not left:
        late=sorted({p for w in W for p,x in state([w])[0].items() if w+"/Cargo.lock" in good and x!=own[w].get(p)});say("LANDED",len(good),"locks:",", ".join(os.path.dirname(p) for p in good));late and say("arrived during the landing, the watcher looks at it:",late[:4]);ALL=[w for w in ALL if w+"/Cargo.lock" not in good];continue
    say("apply-stage.py did not land:",(r.stdout+r.stderr).strip()[-500:])
    if any(sha(p)!=b for p,b in bases.items()):continue
    sys.exit(1)
say(f"{tried} tries; still open: {ALL}");sys.exit(3 if ALL else 0)
