"""🚢️ Lands many of the lock watcher's results at once, under the word of the coordinating session (17:38 and 19:13). Takes the workspaces whose lock Cargo has completed and accepted (state.json, verdict accepted) and whose lock on live is still the one Cargo started from; whether the manifests still agree is asked of Cargo itself, right before the landing. None of these manifests may be younger than two minutes. check-locks.py must say OK, own-locks.py applies the rule for own locks, then apply-stage.py --write; right before it everything is compared once more. Usage, from the checkout root: python3 -I land-offers.py <stage> [--most=n] [--dry-run] [--not=workspace,workspace]. Lands only from 00:30 to 05:00 on 1 January and only while g1-m15, m18 and m21 each have fewer than 200 working-tree files waiting, git objects not counted (coordinating session, 21:55 and 22:20); besides only when `🗑️generated/locks-word` holds its word that the gate's step 4 is on every Mac or put off (23:30), and g1-m15 has sent nothing for half an hour (22:58). Those workspaces first on which most others build. Right before the landing Cargo is asked once more over live with this stage; a lock it would write otherwise is left out."""
import glob,hashlib,json,os,re,shutil,subprocess,sys,time
name=sys.argv[1];opt=dict(a[2:].split("=",1) if "=" in a else (a[2:],"1") for a in sys.argv[2:]);most=int(opt.get("most","40"));leave=[x for x in opt.get("not","").split(",") if x];D=os.path.dirname(os.path.abspath(__file__));K=".cache/f/lock-watch";S=os.path.expanduser("~/.local/share/semio/")+name;say=lambda *a:print(time.strftime("%T"),*a,flush=True)
memo={}
def sha(p,new=False):
    if new or p not in memo:memo[p]=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
    return memo[p]
lock=lambda w:"Cargo.lock" if w in(".","") else w+"/Cargo.lock"
def right():
    memo.clear();s=json.load(open(K+"/state.json"));I=json.load(open(K+"/inventory.json"));out={};why={}
    for w,v in s["workspaces"].items():
        j=v.get("judged") or {}
        if j.get("verdict")!="accepted" or w in leave:continue
        if any(time.time()-os.path.getmtime(I["paths"][n])<120 for n in I["reach"][w] if os.path.isfile(I["paths"][n]) and n>=0 and I["paths"][n].endswith("Cargo.toml")):why["too young"]=why.get("too young",0)+1;continue
        if sha(lock(w))!=j["base"] or not os.path.isfile(K+"/offers/"+j["sum"]):why["lock moved"]=why.get("lock moved",0)+1;continue
        out[w]=(j["base"],j["sum"])
    return out,why
def may():
    """🚦️ Why the locks may not land now, or None."""
    t=time.localtime();most=0
    if not (time.strftime("%F",t)=="2027-01-01" and 30<=60*t.tm_hour+t.tm_min<300):return "outside 00:30 to 05:00 on 1 January"
    if os.path.exists(D+"/🗑️generated/locks-hold"):return "held by the file locks-hold"
    word=D+"/🗑️generated/locks-word"
    if not(os.path.isfile(word) and open(word,encoding="utf8").read().strip()):return "no word yet that the gate's step 4 is through or put off"
    last=max([0]+[int(json.loads(l)["hlc"].split("-")[0])/1000 for f in glob.glob("/Users/Shared/semio-store/v1/origins/g1-m15/segments/*.jsonl") if time.time()-os.path.getmtime(f)<3600 for l in open(f,encoding="utf8",errors="replace")])
    if time.time()-last<1800:return "g1-m15 sent something at "+time.strftime("%T",time.localtime(last))
    for m in("g1-m15","g1-m18","g1-m21"):
        try:d=json.load(open(f"/Users/Shared/semio-store/v1/origins/{m}/attest.json",encoding="utf8"));n=d["queue"]["checkout"] if time.time()-d["wallMs"]/1000<900 else None
        except (OSError,ValueError,KeyError,TypeError):n=None
        if n is None:return f"no fresh record of {m}"
        most=max(most,n)
    return None if most<200 else f"{most} files of the working tree wait on a slow Mac"
def weight():
    """🏛️ How many other workspaces reach a manifest of each workspace."""
    I=json.load(open(K+"/inventory.json"));roots=set(I["reach"]);own={};out={}
    def owner(p):
        d=os.path.dirname(os.path.relpath(p) if os.path.isabs(p) else p)
        while d and d not in roots and d!=os.path.dirname(d):d=os.path.dirname(d)
        return d or "."
    for w,ns in I["reach"].items():
        for o in {own.setdefault(n,owner(I["paths"][n])) for n in ns if n>=0}-{w}:out[o]=out.get(o,0)+1
    return out
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock])))'
def cargo(ws):
    """🦀️ The workspaces whose lock in the stage is exactly what Cargo wants over live as it is now; for the others the reason."""
    q={"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":ws,"overlay":S,"keep":os.path.abspath(K)+"/landing-ask","homes":[os.path.expanduser("~/.cargo"),os.path.abspath(K)+"/fetched"]}
    r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps(q)},capture_output=True,text=True)
    if r.returncode:sys.exit("nothing landed, Cargo could not be asked: "+r.stderr[-500:])
    good=set();bad={}
    for w,v,d,l in json.loads(r.stdout.strip().split("\n")[-1]):
        if v=="fits" and l==open(S+"/tree/"+lock(w),encoding="utf8").read():good.add(w)
        else:bad[w]=v if v!="fits" else "wants another lock"
    return good,bad
no=may()
if no and "dry-run" not in opt:sys.exit("nothing landed: "+no)
def crates(p):
    """📦️ The own crates a lock names."""
    return {re.search(r'name = "([^"]+)"',b)[1] for b in open(p,encoding="utf8").read().split("[[package]]")[1:] if "source = " not in b}
R,why=right();less=[w for w in R if crates(lock(w))-crates(K+"/offers/"+R[w][1])];less and say("LEFT OUT, an own crate would go:",less);R={w:x for w,x in R.items() if w not in less};G=weight();W=sorted(R,key=lambda w:(-G.get(w,0),w))[:most];say(len(R),"are right as they are,",why,"| taking",len(W))
if not W:sys.exit(0)
shutil.rmtree(S,ignore_errors=True)
for w in W:p=S+"/tree/"+lock(w);os.makedirs(os.path.dirname(p),exist_ok=True);shutil.copyfile(K+"/offers/"+R[w][1],p)
json.dump({"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":f"{len(W)} Cargo.lock files follow their manifests, completed and accepted by Cargo","after":[],"deletes":[],"bases":{lock(w):R[w][0] for w in W}},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
c=subprocess.run([sys.executable,"-I",D+"/check-locks.py",name],capture_output=True,text=True).stdout.strip().split("\n")[-1];say(c)
if not c.endswith("| OK"):sys.exit("goes to the coordinating session")
good,odd=cargo(W);say("Cargo once more:",len(good),"fit,",odd or "no other")
if "dry-run" in opt:sys.exit(0)
o=subprocess.run([sys.executable,"-I",D+"/own-locks.py",name],capture_output=True,text=True);say("own-locks.py:",(o.stdout+o.stderr).strip()[-1200:])
held=sorted(lock(w) for w in W if lock(w) not in json.load(open(S+"/stage.json"))["bases"]);held and say("LEFT OUT, another machine's own lock is not covered:",held)
if o.returncode:sys.exit(0 if len(held)==len(W) else 1)
for turn in range(4):
    if turn:
        say("another machine's lock changed in between, judged again");o=subprocess.run([sys.executable,"-I",D+"/own-locks.py",name],capture_output=True,text=True)
        if o.returncode:sys.exit(1)
        later=sorted(lock(w) for w in W if lock(w) not in json.load(open(S+"/stage.json"))["bases"] and lock(w) not in held);later and say("LEFT OUT, another machine's own lock is not covered:",later);held+=later
    B=json.load(open(S+"/stage.json"))["bases"];N,_=right();bad=[p for p in B if not any(lock(w)==p and w in good for w in N)]
    if bad:
        J=json.load(open(S+"/stage.json"))
        for p in bad:J["bases"].pop(p);os.remove(S+"/tree/"+p)
        json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);say(len(bad),"left out, moved meanwhile or refused by Cargo");B=J["bases"]
    if not B:sys.exit(0)
    no=may();told=False
    while no and no.startswith("held by"):
        told or say("prepared, waiting for the hold to end");told=True;time.sleep(10);no=may()
    if told and not no:continue
    if no:sys.exit("nothing landed: "+no)
    r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],name,"--write"],capture_output=True,text=True);left=[p for p in B if sha(p,True)!=sha(S+"/tree/"+p,True)]
    if "CHANGED SINCE IT WAS READ" not in r.stdout+r.stderr or not left:break
say("LANDED",len(B)-len(left),"of",len(B),"locks:",", ".join(os.path.dirname(p) or "." for p in B if p not in left));left and say((r.stdout+r.stderr).strip()[-700:]);sys.exit(1 if left else 0)
