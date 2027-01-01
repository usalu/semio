"""🧩️ What a Mac does while only a part of the two stages has arrived, in the copy turn-9: for every file once "only this one is there" and once "all but this one", and for mixtures drawn by chance, loads each module that runs live (not from the sealed store) in a process of its own. A missing new file is moved aside in the copy, a changed one has live's text. At the end the whole stage lies there again. usage, from the checkout root: python3 -I outside/half-states.py [mixtures, 20]"""
import concurrent.futures as cf,glob,json,os,random,shutil,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/");M=H+"bounded-mirrors/turn-9/";J=H+"wait-outside-joint-CHECK-ONLY-stage";B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
bases=json.load(open(J+"/stage.json"))["bases"];files=[p for p in bases if "🧪️tests" not in p];AWAY=M+".ts/away/";os.makedirs(AWAY,exist_ok=True)
LIVE={"trampoline (every command)":B+"🏛️sealed/🚦️trampoline/🟦️.ts","restart wrapper":B+"🚪️door/🔄️restart/🟦️.ts","reexec":B+"🧷️format-stamps/🔄️reexec/🟨️.mjs","gate":"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts","build host-capacity":B+"🌡️host-capacity/🟦️.ts","sidecar pool":B+"🌐️remote-execution/🛰️sidecar/🏊️pool/🟦️.ts","mcp front":"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🪶️front/🟦️.ts"}
def lay(there):
    for n,p in enumerate(files):
        a=AWAY+str(n)
        if p in there:shutil.copyfile(J+"/tree/"+p,M+p)
        elif bases[p]:shutil.copyfile(p,M+p)
        elif os.path.exists(M+p):os.replace(M+p,a)
def loads(item):
    name,path=item;r=subprocess.run([BUN,"-e",f"await import({json.dumps('./'+path,ensure_ascii=False)});process.exit(0)"],cwd=M,capture_output=True,text=True,errors="replace",timeout=60,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"})
    return name,None if r.returncode==0 else next((l for l in r.stderr.splitlines() if "rror" in l),r.stderr[-200:])[:230]
short=lambda p:p.split("🏗️build/")[-1] if "🏗️build/" in p else p
random.seed(20270101);states=[("nothing yet",set()),("all",set(files))]+[("only "+short(p),{p}) for p in files]+[("all but "+short(p),set(files)-{p}) for p in files]+[(f"mixture {n}",{p for p in files if random.random()<.5}) for n in range(int(sys.argv[1]) if len(sys.argv)>1 else 20)]
bad=0;t=time.time()
for name,there in states:
    lay(there)
    with cf.ThreadPoolExecutor(4) as e:rows=[r for r in e.map(loads,LIVE.items()) if r[1]]
    bad+=bool(rows)
    for m,w in rows:print("FAILS",name,"|",m,"|",w,flush=True)
lay(set(files));print(len(states),"states of",len(files),"program files,",len(LIVE),"modules each:",bad,"states in which something does not load;",round(time.time()-t),"s")
