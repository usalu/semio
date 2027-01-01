"""🚚️ Rebuilds the modules around worker-wire as they lie on g1-m17 (read by the mesh), in a closed box, and loads each one there: as it is, with the first stage, with both. Usage: python3 -I m17-load-trial.py [--live: the same with live's own texts, for comparison] [--who=<machine>] [--own: the machine has an own text of action-handoff; three cases: it stays, is joined with stage 1, is replaced]"""
import base64,json,os,posixpath,re,shutil,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");C="/private/tmp/claude-501/s/721204036117/scratchpad/m17-load/";s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M);shutil.rmtree(C,ignore_errors=True)
B="🧰️framework/🔨️modules/";W=B+"🛰️backbone/🧱️worker-wire/🟦️.ts";A=B+"🌐️browser-bundle/🎯️action-handoff/🟦️.ts";R=re.compile(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n]+)["']""")
WHO=next((a[6:] for a in sys.argv if a.startswith("--who=")),"g1-m17")
users=[]
for r in (B,"🧰️framework/📦️packages","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin","🧰️framework/🛍️products/🦑️repo/🔨️modules"):
    for d,Q,F in os.walk(L+r):
        Q[:]=[q for q in Q if q not in("node_modules","target","dist")]
        for f in F:
            if f.endswith(".ts") and "🧪️tests" not in d and ".test." not in f:
                t=open(d+"/"+f,encoding="utf8",errors="replace").read()
                if "🧱️worker-wire/" in t or "🎯️action-handoff/" in t:users.append((d+"/"+f)[len(L):])
todo={W,A,*users};X={};bare=set()
while todo:
    part=sorted(todo)[:60];todo-=set(part);r={} if "--live" in sys.argv else M.read(WHO,part,100,25) or {}
    for p in part:
        x=r.get(p) or {};b=base64.b64decode(x["base64"]) if x.get("base64") else (open(L+p,"rb").read() if os.path.isfile(L+p) else None)
        if b is None:X[p]=None;continue
        X[p]=b
        if p.endswith(".ts"):
            t=b.decode("utf8","replace");bare|=set(re.findall(r"""from\s*["']([^."'][^"'\n]*)["']""",t))
            for q in R.findall(t)+re.findall(r"""new URL\(\s*["'](\.{1,2}/[^"'\n]+)["']""",t):
                q=posixpath.normpath(posixpath.dirname(p)+"/"+q)
                if q not in X:todo.add(q)
print(time.strftime("%T"),"modules",sum(v is not None for v in X.values()),"| not found:",[p[-60:] for p,v in X.items() if v is None][:6],"| importers",len(users),"| packages:",sorted(bare)[:14],"| differ from live:",sum(v is not None and (not os.path.isfile(L+p) or open(L+p,"rb").read()!=v) for p,v in X.items()),flush=True)
S=[{},{A:open(H+"m17-action-handoff-smallest-1-stage/tree/"+A,"rb").read()}];S.append({**S[1],W:open(H+"m17-action-handoff-smallest-2-stage/tree/"+W,"rb").read()})
NAMES=["as it is","with stage 1","with stages 1 and 2"]
if "--own" in sys.argv:
    live=open(L+A,"rb").read();new=S[1][A];d=C+"merge/";os.makedirs(d,exist_ok=True)
    for n,b in(("own",X[A]),("base",live),("new",new)):open(d+n,"wb").write(b)
    g=subprocess.run(["git","merge-file","-p","own","base","new"],cwd=d,capture_output=True);print("join of its own text with stage 1: conflicts",g.returncode,"| its own text is live's:",X[A]==live)
    S=[{A:X[A]},{A:g.stdout},{A:new}];NAMES=["its own text stays","joined","replaced by live's"]
BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
for k,o in enumerate(S):
    r=C+"box%d/repo/"%k
    for p,b in {**X,**o}.items():
        if b is not None:os.makedirs(os.path.dirname(r+p),exist_ok=True);open(r+p,"wb").write(b)
    os.symlink(L+"node_modules",r+"node_modules")
    for f in("package.json","tsconfig.json","📋️project.json"):shutil.copyfile(L+f,r+f)
    N=[W,A,*sorted(users)];open(r+"run.ts","w",encoding="utf8").write("const N="+json.dumps(N,ensure_ascii=False)+";let ok=0;const bad:string[]=[];for(const n of N){try{await import('./'+n);ok++;}catch(e){bad.push([...n].slice(-60).join('')+' | '+String((e as Error).message).replaceAll(import.meta.dir,'').slice(0,260));}}console.log(JSON.stringify({ok,of:N.length,bad}));process.exit(0);\n")
    q=subprocess.run(["nice","-n","10","/bin/sh",T+"closed-box.sh",C+"box%d"%k,BUN,"run.ts"],cwd=r,capture_output=True,text=True,env={**os.environ,"LC_ALL":"en_US.UTF-8"},timeout=200);l=[x for x in q.stdout.splitlines() if x.startswith('{"ok"')]
    print(time.strftime("%T"),WHO+", "+NAMES[k],end=": ")
    if l:
        j=json.loads(l[-1]);print("loaded",j["ok"],"of",j["of"]);[print("     ",b.encode("utf8","replace").decode()) for b in j["bad"][:8]]
    else:print("no answer",q.returncode,(q.stdout+q.stderr)[-400:])
shutil.rmtree(C,ignore_errors=True)
