#!/bin/sh
# 🔂️ Takes raster's lock out of named-crates-are-there-stage (live has a newer one), lets Cargo judge the hub over live and the stage once more, puts the hub's lock in if it became another one (check-locks.py must say OK), then land-named-crates.py. Usage, from the checkout root: sh again-and-land.sh
D="$(dirname "$0")"; python3 -I - "$D" <<'P' || exit 1
import hashlib,json,os,shutil,subprocess,sys
D=sys.argv[1];H=os.path.expanduser("~/.local/share/semio/");S=H+"named-crates-are-there-stage";K=os.path.abspath(".cache/f/lock-watch");J=json.load(open(S+"/stage.json"));B=J["bases"];sha=lambda b:hashlib.sha256(b).hexdigest();L="🌎️hub/Cargo.lock"
for p in [p for p in B if "🖨️raster" in p]:B.pop(p);os.remove(S+"/tree/"+p)
json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);old=open(L,"rb").read()
JS='const q=JSON.parse(process.env.LOCK_ASK);const{lockCorrectionV1}=await import(q.module);const m=await lockCorrectionV1({root:q.root,workspaces:q.workspaces,overlay:q.overlay,keep:q.keep,homes:q.homes});console.log(JSON.stringify([...m].map(([w,a])=>[w,a.verdict,a.detail,a.lock,a.outside])))'
r=subprocess.run([os.path.expanduser("~/.bun/bin/bun"),"-e",JS],env={**os.environ,"LOCK_ASK":json.dumps({"module":os.path.abspath("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts"),"root":os.getcwd(),"workspaces":["🌎️hub"],"overlay":S,"keep":K+"/union-new-crates","homes":[os.path.expanduser("~/.cargo"),K+"/fetched"]})},capture_output=True,text=True)
if r.returncode:sys.exit(r.stderr[-400:])
w,v,d,l,o=json.loads(r.stdout.strip().split("\n")[-1])[0];print("hub:",v,d[:600],o[:3],flush=True)
if v!="fits" or o or open(L,"rb").read()!=old:sys.exit("not judged clean, nothing landed")
if l.encode()==old:B.pop(L,None);os.path.exists(S+"/tree/"+L) and os.remove(S+"/tree/"+L)
else:os.makedirs(S+"/tree/🌎️hub",exist_ok=True);print("the hub's lock is","the agreed one" if os.path.exists(S+"/tree/"+L) and open(S+"/tree/"+L).read()==l else "a new text",flush=True);open(S+"/tree/"+L,"w").write(l);B[L]=sha(old)
json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
if L in B:
    T=H+"named-crates-locks-CHECK-ONLY-stage";shutil.rmtree(T,ignore_errors=True);os.makedirs(T+"/tree/🌎️hub");shutil.copyfile(S+"/tree/"+L,T+"/tree/"+L);json.dump({**J,"bases":{L:B[L]}},open(T+"/stage.json","w"),ensure_ascii=False)
    c=subprocess.run([sys.executable,"-I",D+"/check-locks.py","named-crates-locks-CHECK-ONLY-stage"],capture_output=True,text=True).stdout.strip().split("\n")[-1];print(c,flush=True)
    if not c.endswith("| OK"):sys.exit("check-locks.py says no")
P
s="$(python3 -I .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stage-sum.py named-crates-are-there-stage | cut -d' ' -f1)"; echo "sum $s"
exec python3 -I "$D/land-named-crates.py" named-crates-are-there-stage "$s" "🔊️acoustic/🔨️modules=g1-m21" "🥞️psd=g1-m18"
