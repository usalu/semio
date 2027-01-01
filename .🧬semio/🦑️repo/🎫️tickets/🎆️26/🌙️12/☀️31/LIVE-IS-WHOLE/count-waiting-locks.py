"""🧮️ Whose unsent packages the ready locks wait for, in full and without asking a Mac: lays the watcher's ready locks as check-only stages, and gives fast-landings' locks-others-need.py the answers free-locks.py saved last (🗑️generated/own-texts-*.txt). Writes every reason whole to 🗑️generated/locks-wait-full.json. Says how old the answers are. Lands nothing. Usage, from the checkout root: python3 -I count-waiting-locks.py"""
import glob,hashlib,json,os,re,shutil,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));F=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/";K=".cache/f/lock-watch";H=os.path.expanduser("~/.local/share/semio/");lock=lambda w:"Cargo.lock" if w=="." else w+"/Cargo.lock";sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
R={w:v["judged"] for w,v in json.load(open(K+"/state.json"))["workspaces"].items() if (v.get("judged") or {}).get("verdict")=="accepted" and os.path.isfile(lock(w)) and sha(lock(w))==v["judged"]["base"]};R.pop("✏️s",None);W=sorted(R);A=sorted(glob.glob(D+"/🗑️generated/own-texts-[0-9]*.txt"));every=D+"/🗑️generated/own-texts-all.txt";open(every,"w",encoding="utf8").write("".join(open(a,encoding="utf8").read() for a in A));print("answers of the Macs from",time.strftime("%d %b %H:%M",time.localtime(min(map(os.path.getmtime,A)))),"|",len(W),"ready locks",flush=True);rows={}
n="locks-counting-CHECK-ONLY-stage";S=H+n;shutil.rmtree(S,ignore_errors=True);names={lock(w):w for w in W}
for w in W:p=S+"/tree/"+lock(w);os.makedirs(os.path.dirname(p),exist_ok=True);shutil.copyfile(K+"/offers/"+R[w]["sum"],p)
json.dump({"version":1,"id":n[:-6],"lane":"agent","title":"check only","after":[],"deletes":[],"bases":{lock(w):R[w]["base"] for w in W}},open(S+"/stage.json","w"),ensure_ascii=False)
found=lambda l:[w for p,w in names.items() if re.search(r"(^|[\s|])"+re.escape(p)+r"($|[\s|:])",l)]
keep=[l for l in open(every,encoding="utf8").read().split("\n") if "Cargo.lock" not in l or found(l)];open(every,"w",encoding="utf8").write("\n".join(keep))
r=subprocess.run([sys.executable,"-I",F+"locks-others-need.py",n,every],capture_output=True,text=True);print(r.stderr[-300:])
for l in r.stdout.split("\n"):
    for w in found(l):rows.setdefault(w,[]).append(l)
shutil.rmtree(S,ignore_errors=True)
json.dump(rows,open(D+"/🗑️generated/locks-wait-full.json","w",encoding="utf8"),ensure_ascii=False);print(len(rows),"locks with an answer,",len(W)-len(rows),"without")
