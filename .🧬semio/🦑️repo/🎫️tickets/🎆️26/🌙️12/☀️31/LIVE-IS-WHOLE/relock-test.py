"""🧪️ Can the owner of an unsent lock make it again without a network once live's lock has replaced it? Takes the crates in which their secured lock differs from live's, reads exactly those manifests on their machine (new crates by the paths those manifests name), lays them with live's NEW lock (from a stage) over a copy, and lets Cargo complete it offline. Usage, from the checkout root: python3 -I relock-test.py <machine> <secured lock> <workspace> <stage>"""
import base64,glob,importlib.util as iu,json,os,posixpath,re,shutil,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
M,own,w,stage=sys.argv[1:5];H=os.path.expanduser("~/.local/share/semio/");S=H+"relock-test-CHECK-ONLY-stage";K=os.path.abspath(".cache/f/lock-watch");shutil.rmtree(S,ignore_errors=True)
def pk(t):return {re.search('name = "(.*?)"',b)[1]:(("source = " in b),set(re.findall(r'(?m)^ "(.*?)"',b))) for b in t.split("[[package]]")[1:]}
L="Cargo.lock" if w=="." else w+"/Cargo.lock";new=open(H+stage+"/tree/"+L).read();a,l=pk(open(own).read()),pk(new);diff=[k for k in a if not a[k][0] and k in l and a[k][1]!=l[k][1]];extra=[k for k in a if k not in l];print("differ:",diff,"| only there:",extra)
if any(a[k][0] for k in extra):sys.exit("an outside package only there, the rule does not hold")
P={};
for f in json.load(open(K+"/inventory.json"))["paths"]:
    if f.endswith("Cargo.toml") and os.path.isfile(f):
        n=re.search(r'(?m)^name *= *"(.*?)"',open(f,encoding="utf8").read());n and P.setdefault(n[1],f)
bases={L:None};texts={L:new.encode()};todo=[P[k] for k in diff]
while todo:
    r=m.read(M,todo,timeout=40) or sys.exit(M+" no clean answer");nxt=[]
    for p in todo:
        if "base64" not in r[p]:sys.exit("not there: "+p)
        t=base64.b64decode(r[p]["base64"]);texts[p]=t;here=os.path.isfile(p) and open(p,"rb").read()==t;print("same as live" if here else "differs from live" if os.path.isfile(p) else "new there",p[-90:])
        for q in re.findall(r'path *= *"([^"]*)"',t.decode()):
            c=posixpath.normpath(posixpath.join(posixpath.dirname(p),q))+"/Cargo.toml"
            if not q.endswith(".rs") and (not os.path.isfile(c) or not here) and c not in texts and c not in nxt:nxt.append(c)
    todo=nxt
for p,t in texts.items():os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"wb").write(t);bases[p]=None
json.dump({"version":1,"id":"relock-test-CHECK-ONLY","lane":"agent","title":"test only","after":[],"deletes":[],"bases":bases},open(S+"/stage.json","w"),ensure_ascii=False)
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":[w],"overlay":S,"keep":K+"/union-relock","homes":[os.path.expanduser("~/.cargo")]})},capture_output=True,text=True)
if r.returncode:sys.exit(r.stderr[-500:])
w,v,d,t,o=json.loads(r.stdout.strip().split("\n")[-1])[0];z=pk(t);print(time.strftime("%T"),"Cargo, offline:",v,d[:500],"| outside changed:",o,"| its own crates back:",[k in z for k in extra],"| dependencies as in the own lock:",[z.get(k,(0,0))[1]>=a[k][1] for k in diff])
