"""📦️ Lays one source folder for a worker from live as it is now, with stages over it and a lock Cargo has accepted for exactly that text, so that `--locked` holds there. Usage, from the checkout root: python3 -I lay-with-lock.py <stage,stage…> <prefix> <list.tsv> <name> [--tests]. The union stays as <prefix>-<name>-union-CHECK-ONLY-stage; if a base has moved, or Cargo refuses, no folder is laid and the reason is said."""
import hashlib,json,os,shutil,subprocess,sys,time
stages,prefix,tsv,name=sys.argv[1:5];tests=sys.argv[5:];D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");U=H+f"{prefix}-{name}-union-CHECK-ONLY-stage";K=os.path.abspath(".cache/f/lock-watch");sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;say=lambda *a:print(time.strftime("%T"),name,*a,flush=True)
row=next(l for l in open(tsv,encoding="utf8").read().split("\n") if l.split("\t")[0]==name);w=row.split("\t")[1];L="Cargo.lock" if w=="." else w+"/Cargo.lock";B={};shutil.rmtree(U,ignore_errors=True);os.makedirs(U+"/tree")
for s in stages.split(","):
    for p,b in json.load(open(H+s+"/stage.json"))["bases"].items():
        t=H+s+"/tree/"+p
        if p.endswith("Cargo.lock") or sha(p)==sha(t):continue
        if sha(p)!=b:sys.exit(f"{name}: live has moved under {s}: {p}")
        os.makedirs(os.path.dirname(U+"/tree/"+p),exist_ok=True);shutil.copyfile(t,U+"/tree/"+p);B[p]=b
book=lambda:json.dump({"version":1,"id":os.path.basename(U)[:-6],"lane":"agent","title":"check only","after":[],"deletes":[],"bases":B},open(U+"/stage.json","w"),ensure_ascii=False);book()
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
r=subprocess.run(["nice","-n","5",os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":[w],"overlay":U,"keep":K+"/union-lay","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
if r.returncode:sys.exit(name+": "+r.stderr[-400:])
_,v,d,l,o=json.loads(r.stdout.strip().split("\n")[-1])[0];say("Cargo:",v,d[:400],o[:3])
if v!="fits":sys.exit(1)
if hashlib.sha256(l.encode()).hexdigest()!=sha(L):os.makedirs(os.path.dirname(U+"/tree/"+L),exist_ok=True);open(U+"/tree/"+L,"w").write(l);B[L]=sha(L);book();say("with a new lock")
one=D+f"/🗑️generated/one-{prefix}-{name}.tsv";open(one,"w").write(row+"\n");shutil.rmtree(H+f"{prefix}-{name}-folder",ignore_errors=True)
r=subprocess.run(["sh",D+"/folders.sh",os.path.basename(U),prefix,one],env={**os.environ,"FLAGS":"--with=🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index,🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema"+os.environ.get("WITH_MORE","")+" "+" ".join(tests)},capture_output=True,text=True);say(r.stdout.strip()[-300:],"kernel",(sha(H+f"{prefix}-{name}-folder/🧰️framework/🔨️modules/🎠️kernel/🦀️.rs") or "none")[:8])
import re,posixpath
def follow(F):
    """🏗️ Adds what the crates' build.rs files name by #[path] or include and the folder lacks, from the union stage or live, and what those files name in turn."""
    todo=[os.path.relpath(os.path.join(d,"build.rs"),F) for d,s,f in os.walk(F) if "build.rs" in f];seen=set();new=[];lost=[]
    while todo:
        p=todo.pop()
        if p in seen or not p.endswith(".rs"):continue
        seen.add(p)
        for a in re.findall(r'(?:#\[path *= *"|include\w*!\(\s*")([^"]+)"',open(F+"/"+p,encoding="utf8",errors="replace").read()):
            q=posixpath.normpath(posixpath.join(posixpath.dirname(p),a))
            if q.startswith("..") or a.startswith("/"):continue
            if not os.path.exists(F+"/"+q):
                src=U+"/tree/"+q if os.path.isfile(U+"/tree/"+q) else q
                if not os.path.isfile(src):lost.append((p,q));continue
                os.makedirs(os.path.dirname(F+"/"+q),exist_ok=True);shutil.copyfile(src,F+"/"+q);new.append(q)
            todo.append(q)
    return new,lost
if os.path.isdir(H+f"{prefix}-{name}-folder"):
    n,m=follow(H+f"{prefix}-{name}-folder");say(len(n),"files added for build scripts",[x[-60:] for x in n[:6]]);m and say("NAMED BY A BUILD SCRIPT AND NOWHERE:",[(a[-50:],b[-60:]) for a,b in m[:6]])
    r=subprocess.run([sys.executable,"-I",D+"/named-but-nowhere.py",f"{prefix}-{name}-folder"],capture_output=True,text=True);say(r.stdout.strip()[-900:]);r.returncode and sys.exit(f"{name}: DO NOT SEND, a program names a file that is nowhere")
