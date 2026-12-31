#!/usr/bin/env python3
"""🚌 share-a-turn.py <number> <stage name>...: several small waiting stages share one light turn. Lays `shared-turn-<number>-CHECK-ONLY-stage` with the texts of all stages that share no file and fit live, and `shared-turn-<number>.txt` with the test files their waiting runs name (read from the running commands). A stage that shares a file with an earlier one, does not fit live, has no waiting run or a STOP in its reach (a stricter lock would then hold for all) is left out and named. A green file counts for its stage, tested together with the others; a red one is repeated on its stage alone. `--say <log> <number>`: the verdict per stage."""
import hashlib,json,os,re,shutil,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");G=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def waiting():
    out={}
    for l in subprocess.run(["ps","-Aww","-o","command="],capture_output=True,text=True,env={**os.environ,"LC_ALL":"en_US.UTF-8"}).stdout.split("\n"):
        w=l.split()
        for i,x in enumerate(w):
            if x.endswith("parallel-stage-test.sh") and i+1<len(w) and w[i+1].endswith("-stage"):out.setdefault(w[i+1],set()).update(y for y in w[i+2:] if y.startswith(("🧰️","✏️")) and y.endswith((".ts",".mts",".tsx")));break
    return out
def reach(s):return subprocess.run([sys.executable,"-I",os.path.dirname(os.path.abspath(__file__))+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/stage-reach.py",s],capture_output=True,text=True,cwd=L).stdout.startswith("clean")
def lay(n,names):
    runs=waiting();name=f"shared-turn-{n}-CHECK-ONLY-stage";assert not os.path.exists(S+name);bases={};plan={}
    for s in names:
        b=json.load(open(S+s+"/stage.json"))["bases"];t=[f for f in runs.get(s,()) if os.path.isfile(L+f) or os.path.isfile(S+s+"/tree/"+f)]
        why="no waiting run" if not t else "does not fit live" if any(h(L+p)!=v for p,v in b.items()) else "shares a file" if set(b)&set(bases) else "STOP in its reach" if not reach(s) else None
        if why:print("left out",s,"|",why);continue
        for p,v in b.items():
            q=S+s+"/tree/"+p
            if os.path.isfile(q):os.makedirs(os.path.dirname(S+name+"/tree/"+p),exist_ok=True);shutil.copyfile(q,S+name+"/tree/"+p)
            bases[p]=v
        plan[s]=sorted(t);print("taken",s,len(b),"files,",len(t),"tests")
    like=json.load(open(S+next(iter(plan))+"/stage.json"));json.dump({"version":like.get("version",1),"lane":like.get("lane"),"id":name,"title":"CHECK ONLY, never landed: small stages sharing a turn: "+", ".join(plan),"bases":bases,"deletes":[]},open(S+name+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    json.dump(plan,open(G+f"shared-turn-{n}.json","w"),ensure_ascii=False);tests=sorted({f for t in plan.values() for f in t});open(G+f"shared-turn-{n}.txt","w").write("\n".join(tests)+"\n");print(len(plan),"stages,",len(bases),"files,",len(tests),"test files")
def say(log,n):
    got={m[2]:int(m[1]) for m in re.finditer(r"^\[check\] exit (\d+),.*?(🧰️\S+|✏️\S+)",open(log,encoding="utf8",errors="replace").read(),re.M)}
    for s,t in json.load(open(G+f"shared-turn-{n}.json")).items():
        r=[f for f in t if got.get(f)];m=[f for f in t if f not in got];print("GREEN" if not r and not m else "RED" if r else "NOT ALL RAN",s,f"{len(t)-len(r)-len(m)} of {len(t)}",*[x[-70:] for x in r+m],sep=" | ")
if __name__=="__main__":
    if sys.argv[1:2]==["--say"]:say(*sys.argv[2:4])
    elif len(sys.argv)<3:sys.exit(__doc__)
    else:lay(sys.argv[1],sys.argv[2:])
