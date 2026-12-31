"""🧩️ Waits for change-sets' stage of a base crate and does at once what is ours: compares its files with those that compiled, makes the locks of root and framework over it as a second stage (`after` the first), and the hub's lock, with the good hub list if live has the old one, as a third, judges them with check-locks.py and own-locks.py, and lays the folders for the compile (the crate itself, and semio-plugin as a user). Lands nothing. Usage, from the checkout root: python3 -I over-the-set.py <set stage> <locks stage> <compiled stage> <minutes>"""
import hashlib,json,os,shutil,subprocess,sys,time
A,L,C=sys.argv[1:4];limit=time.time()+60*float(sys.argv[4]);D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser("~/.local/share/semio/");K=os.path.abspath(".cache/f/lock-watch");say=lambda *a:print(time.strftime("%T"),*a,flush=True);sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def ready():
    if not os.path.isfile(H+A+"/stage.json"):return False
    try:return all(sha(p)==b for p,b in json.load(open(H+A+"/stage.json"))["bases"].items())
    except ValueError:return False
while not ready():
    if time.time()>limit:sys.exit("no stage in this time")
    time.sleep(10)
time.sleep(5);J=json.load(open(H+A+"/stage.json"));B=J["bases"];old=json.load(open(H+C+"/stage.json"))["bases"];new=[p for p in B if sha(H+A+"/tree/"+p)!=sha(H+C+"/tree/"+p)];gone=[p for p in old if p not in B and sha(p)!=sha(H+C+"/tree/"+p)]
say("the set is there:",len(B),"files; other than what compiled:",[p[-60:] for p in new],"| compiled but not in the set:",[p[-60:] for p in gone]);moved=[p for p,b in B.items() if sha(p)!=b];moved and say("BASES MOVED:",moved)
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
HL="🌎️hub/Cargo.toml";GOOD=H+"hub-lists-no-moved-apps-again-stage/tree/"+HL;bad="📗️eurocode/🗃️apps/🌍️en1997" in open(HL,encoding="utf8").read()
S=H+L;S2=H+L.replace("-locks-","-hub-");[shutil.rmtree(x,ignore_errors=True) for x in(S,S2)];G={};G2={HL:sha(HL)} if bad else {}
if bad:os.makedirs(S2+"/tree/🌎️hub");shutil.copyfile(GOOD,S2+"/tree/"+HL);say("live has the old hub list; the good one goes into",os.path.basename(S2))
U=H+L[:-6]+"-over-CHECK-ONLY-stage";shutil.rmtree(U,ignore_errors=True);shutil.copytree(H+A,U);u=json.load(open(U+"/stage.json"))
if bad:os.makedirs(U+"/tree/🌎️hub",exist_ok=True);shutil.copyfile(GOOD,U+"/tree/"+HL);u["bases"][HL]=sha(HL)
json.dump(u,open(U+"/stage.json","w"),ensure_ascii=False)
r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":[".","🧰️framework","🌎️hub"],"overlay":U,"keep":K+"/union-new-crates","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
if r.returncode:sys.exit(r.stderr[-500:])
for w,v,d,l,o in json.loads(r.stdout.strip().split("\n")[-1]):
    say(w,v,d[:500],o[:3]);p="Cargo.lock" if w=="." else w+"/Cargo.lock"
    if v=="fits" and not o and hashlib.sha256(l.encode()).hexdigest()!=sha(p):x,y=(S2,G2) if "🌎️hub" in p else (S,G);os.makedirs(os.path.dirname(x+"/tree/"+p),exist_ok=True);open(x+"/tree/"+p,"w").write(l);y[p]=sha(p)
if G2:json.dump({"version":1,"id":os.path.basename(S2)[:-6],"lane":"agent","title":"the hub's good list and its lock, over "+A[:-6],"after":[J["id"]],"deletes":[],"bases":G2},open(S2+"/stage.json","w"),ensure_ascii=False,indent=1);say("hub stage:",list(G2))
if G:
    json.dump({"version":1,"id":L[:-6],"lane":"agent","title":"the locks of framework and hub that go with "+A[:-6],"after":[],"deletes":[],"bases":G},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
    for t in("check-locks.py","own-locks.py"):q=subprocess.run([sys.executable,"-I",D+"/"+t,L],capture_output=True,text=True);say(t,(q.stdout+q.stderr).strip()[-700:])
    j=json.load(open(S+"/stage.json"));j["after"]=[J["id"]];json.dump(j,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);say(len(j["bases"]),"locks, after",j["after"],subprocess.run([sys.executable,"-I",".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stage-sum.py",L],capture_output=True,text=True).stdout.strip())
json.dump({"set":sorted((p,sha(H+A+"/tree/"+p)) for p in B)},open(D+"/🗑️generated/set-now.json","w"),ensure_ascii=False)
open(D+"/whole-26.tsv","w").write("framework\t🧰️framework\tsemio-framework-pack-json,semio-framework-pack-json-core,semio-ui-wgpu-paint\nplugin\t.\tsemio-plugin\nrepo\t.\tsemio-framework-repo-remote-execution-status,semio-framework-repo-remote-cache-status,semio-framework-repo-fleet-worker-report\n")
more=","+",".join(sorted({os.path.dirname(p) for p in B if "/🧫️fixtures/" in p})) if any("/🧫️fixtures/" in p for p in B) else ""
for n,x in(("framework",["--tests"]),("plugin",[]),("repo",[])):
    q=subprocess.run([sys.executable,"-I",D+"/lay-with-lock.py",A,"whole-26",D+"/whole-26.tsv",n,*x],env={**os.environ,"WITH_MORE":more},capture_output=True,text=True);say((q.stdout+q.stderr).strip()[-600:])
    F=H+f"whole-26-{n}-folder/";lack=[p[-70:] for p in B if not os.path.isfile(F+p) or sha(F+p)!=sha(H+A+"/tree/"+p)] if os.path.isdir(F) else "no folder";say(n,"of the set not in the folder or another text:",lack)
