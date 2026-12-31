"""🧾️ Brings an author's changed workspace list together with the new manifests it names, when a workspace on live cannot load without them. Conditions: the list only adds lines to live's text; every manifest it names that live lacks comes along (and src/lib.rs where Cargo would refuse the crate); all are the author's bytes, five minutes quiet, read again right before; Cargo accepts the workspaces named and their locks pass check-locks.py; own locks by own-locks.py. With --land it lands, ONLY on the coordinating session's word for the case; without, it lays and judges. Usage, from the checkout root: python3 -I bring-list.py <stage> <machine> <list> <workspace,workspace> [--land]"""
import base64,difflib,glob,hashlib,importlib.util as iu,json,os,posixpath,re,shutil,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
name,M,C,W=sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4].split(",");land="--land" in sys.argv;D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");S,T=H+name,H+name[:-6]+"-locks-stage";K=os.path.abspath(".cache/f/lock-watch");R=os.path.dirname(C);say=lambda *a:print(time.strftime("%T"),*a,flush=True);sha=lambda b:hashlib.sha256(b).hexdigest();live=lambda p:sha(open(p,"rb").read()) if os.path.isfile(p) else None
def rd(P):
    r=next((x for x in(m.read(M,P,timeout=30) for _ in range(5)) if x),None) or sys.exit(M+" gives no clean answer");o={}
    for p in P:
        if "base64" not in r[p]:sys.exit(f"{M} does not hold {p}")
        a=time.time()-r[p]["mtimeMs"]/1000
        if a<300:say(f"{a:.0f} s old, waiting:",p[-70:]);time.sleep(301-a);return rd(P)
        o[p]=base64.b64decode(r[p]["base64"])
    return o
def ask(o):
    JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
    r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":W,"overlay":o,"keep":K+"/union-new-crates","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
    if r.returncode:sys.exit(r.stderr[-400:])
    return json.loads(r.stdout.strip().split("\n")[-1])
def book(d,b,**k):json.dump({"version":1,"id":os.path.basename(d)[:-6],"lane":"agent","title":f"a workspace list of {M} with the new crates it names, and the locks","after":[],"deletes":[],"bases":b,**k},open(d+"/stage.json","w"),ensure_ascii=False,indent=1)
for turn in range(5):
    F=rd([C]);now=open(C,"rb").read();d=[l for l in difflib.ndiff(now.decode().split("\n"),F[C].decode().split("\n")) if l[0] in "+-"]
    if any(l[0]=="-" for l in d):sys.exit("the list takes lines out, not covered: "+str([l for l in d if l[0]=="-"][:4]))
    n=[posixpath.normpath(R+"/"+x)+"/Cargo.toml" for x in re.findall(r'(?m)^\s*"([^"*]+🦀️rust)",?$',F[C].decode())];n=[p for p in n if not os.path.isfile(p)]
    if n:F.update(rd(n))
    lib=[posixpath.dirname(p)+"/src/lib.rs" for p in n if not re.search(r'(?m)^path *= *"[^"]*\.rs"',F[p].decode())];lib and F.update(rd(lib))
    for x in(S,T):shutil.rmtree(x,ignore_errors=True);os.makedirs(x+"/tree")
    B={}
    def put(p,b,base,*to):
        for x in to:os.makedirs(os.path.dirname(x+"/tree/"+p),exist_ok=True);open(x+"/tree/"+p,"wb").write(b)
    for p,b in F.items():
        if live(p)!=sha(b):put(p,b,None,S);B[p]=live(p)
    book(S,B);A=ask(S);G={}
    for w,v,x,l,o in A:say(w[-50:],v,x[:500],o[:3])
    if any(v!="fits" or o for _,v,_,_,o in A):sys.exit("Cargo does not accept it")
    for w,v,x,l,o in A:
        L=w+"/Cargo.lock"
        if sha(l.encode())!=live(L):put(L,l.encode(),None,S,T);G[L]=live(L)
    k={}
    if G:
        book(T,G);c=subprocess.run([sys.executable,"-I",D+"/check-locks.py",os.path.basename(T)],capture_output=True,text=True).stdout.strip().split("\n")[-1];say(c)
        if not c.endswith("| OK"):sys.exit("goes to the coordinating session")
    book(S,{**B,**G});say(len(B)+len(G),"files:",[p[-60:] for p in {**B,**G}])
    if not land:sys.exit(0)
    if G:
        q=subprocess.run([sys.executable,"-I",D+"/own-locks.py",os.path.basename(T)],capture_output=True,text=True);say((q.stdout+q.stderr).strip()[-500:]);J=json.load(open(T+"/stage.json"));k={x:J[x] for x in("ownTextsAllowed","ownTextsReason") if x in J}
        for p in [p for p in G if p not in J["bases"]]:G.pop(p);os.remove(S+"/tree/"+p);say("lock left out, own text not covered:",p)
    B.update(G);book(S,B,**k)
    if rd(list(F))!=F or any(live(p)!=b for p,b in B.items()):say("something moved, again");continue
    r=subprocess.run([sys.executable,"-I",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py")[0],os.path.basename(S),"--write"],capture_output=True,text=True);t=(r.stdout+r.stderr).strip()
    if all(live(p)==sha(open(S+"/tree/"+p,"rb").read()) for p in B):say("LANDED",len(B),"files");A=ask(H+"empty-CHECK-ONLY-stage");[say("on live:",w[-50:],v,"lock as it is" if sha(l.encode())==live(w+"/Cargo.lock") else "lock needs another text",x[:300]) for w,v,x,l,o in A];sys.exit(0)
    say(t[-700:])
    if "STOP: a machine holds" in t:sys.exit("an own text that is not covered")
sys.exit("not landed in five turns")
