"""🗝️ Lands the hub's list and its lock on the coordinating session's words of 31 December (19:50, 19:55 and 20:00): own texts of g1-m02 and g1-m08 still have the sums allowed, g1-m20's is f255b35a, unchanged for ten minutes, or the good list; g1-m15 has sent nothing for ten minutes (23:25); live's list is still f255b35a; Cargo accepts the hub over the stage, lock made anew if needed; check-locks.py OK, or exactly the four leftovers en1997 and en1998 go (yes of 20:10); then apply-stage.py, then cargo metadata --locked --offline over live as proof. Usage, from the checkout root: python3 -I hub-rest.py"""
import glob,hashlib,importlib.util as iu,json,os,re,shutil,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");S=H+"hub-opens-again-2-stage";C,L="🌎️hub/Cargo.toml","🌎️hub/Cargo.lock";K=os.path.abspath(".cache/f/lock-watch");say=lambda *a:print(time.strftime("%T"),*a,flush=True);sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();ALLOW={"g1-m02":"1a4b8d98383c","g1-m08":"6f3e32e2a028","g1-m20":"f255b35ab584"}
FOUR=["semio-hub-norm-eurocode-en1997-editor","semio-hub-norm-eurocode-en1997-viewer","semio-hub-norm-eurocode-en1998-editor","semio-hub-norm-eurocode-en1998-viewer"]
def quiet():
    """🤫️ Waits until g1-m15 has sent nothing for ten minutes."""
    while True:
        last=0
        for f in glob.glob("/Users/Shared/semio-store/v1/origins/g1-m15/segments/*.jsonl"):
            if time.time()-os.path.getmtime(f)<1800:last=max([last]+[int(json.loads(l)["hlc"].split("-")[0])/1000 for l in open(f,encoding="utf8",errors="replace")])
        if time.time()-last>=600:return
        say("g1-m15 sent something at",time.strftime("%T",time.localtime(last)),"- waiting");time.sleep(max(15,601-(time.time()-last)))
def own():
    for M,a in ALLOW.items():
        r=next((x for x in(m.read(M,[C],timeout=30) for _ in range(4)) if x),None) or sys.exit(M+" gives no clean answer");q=r[C]
        if q["sha256"]==sha(S+"/tree/"+C) :continue
        if q["sha256"][:12]!=a:sys.exit(f"{M} has another text now: {q['sha256'][:12]}")
        if M=="g1-m20" and time.time()-q["mtimeMs"]/1000<600:say("g1-m20 not quiet for ten minutes yet, waiting");time.sleep(601-(time.time()-q["mtimeMs"]/1000));return own()
quiet();own();JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
for turn in range(4):
    if sha(C)[:8]!="f255b35a":sys.exit("live's list is another one now: "+sha(C)[:8])
    old=sha(L);J=json.load(open(S+"/stage.json"));J["bases"]={C:sha(C)};shutil.rmtree(S+"/tree/🌎️hub/Cargo.lock",ignore_errors=True);os.path.exists(S+"/tree/"+L) and os.remove(S+"/tree/"+L);J["ownTextsAllowed"]=list(ALLOW.values());J["ownTextsReason"]="words of the coordinating session, 31 December, 19:50, 19:55, 20:00, 21:13, 21:28 and 23:25, for exactly these sums; secured in own-locks-secured";json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
    r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":["🌎️hub"],"overlay":S,"keep":K+"/union-new-crates","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
    if r.returncode:sys.exit(r.stderr[-400:])
    w,v,d,l,o=json.loads(r.stdout.strip().split("\n")[-1])[0];say("hub:",v,d[:500],o[:3])
    if v!="fits" or o:sys.exit("Cargo does not accept it")
    if sha(L)!=old:say("the lock moved, again");continue
    if hashlib.sha256(l.encode()).hexdigest()!=old:
        open(S+"/tree/"+L,"w").write(l);J["bases"][L]=old;json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);T=H+"hub-opens-lock-CHECK-ONLY-stage";shutil.rmtree(T,ignore_errors=True);os.makedirs(T+"/tree/🌎️hub");shutil.copyfile(S+"/tree/"+L,T+"/tree/"+L);json.dump({**J,"bases":{L:old}},open(T+"/stage.json","w"),ensure_ascii=False)
        c=subprocess.run([sys.executable,"-I",D+"/check-locks.py","hub-opens-lock-CHECK-ONLY-stage"],capture_output=True,text=True).stdout.strip().split("\n")[-1];say(c);pk=lambda x:{re.search('name = "(.*?)"',b)[1]:b for b in x.split("[[package]]")[1:]};was,now=pk(open(L).read()),pk(l);gone=sorted(k for k in was if k not in now);more=sorted(k for k in now if k not in was)
        if not c.endswith("| OK") and not(gone==FOUR and not more and "outside added 0 removed 0 changed 0" in c):sys.exit(f"lock check says no: gone {gone[:6]}, more {more[:6]}")
        say("goes:",gone)
    quiet();own();r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],"hub-opens-again-2-stage","--write"],capture_output=True,text=True);t=(r.stdout+r.stderr).strip()
    if all(sha(p)==sha(S+"/tree/"+p) for p in J["bases"]):say("LANDED",list(J["bases"]));break
    say(t[-600:])
    if "STOP: a machine holds" in t:sys.exit("an own text that is not covered")
else:sys.exit("not landed in four turns")
B=open(D+"/🗑️generated/toolchain").read().strip();h="/private/tmp/claude-501/s/660433929186/scratchpad/home-online"
for home in(h,K+"/union-new-crates"):
    r=subprocess.run([B+"/cargo","metadata","--locked","--offline","--format-version","1","--manifest-path",os.path.abspath(C)],cwd="/private/tmp",env={"PATH":"/usr/bin:/bin","HOME":h,"CARGO_HOME":home,"RUSTC":B+"/rustc"},capture_output=True,text=True)
    if not r.returncode:say("PROOF: cargo metadata --locked --offline over live, exit 0,",len(json.loads(r.stdout)["workspace_members"]),"members");break
    say("proof not given:",r.stderr.strip()[-300:])
