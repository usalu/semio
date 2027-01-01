#!/usr/bin/env python3
"""🔁️ take-over-new-text.py <stage> [<joint check-only stage>...]: after an author changed a stage, copies its changed files into the joint stages named, drops the waiting runs of all of them and queues the same test files anew, and puts the stage back near the front of the types queue. Says what changed and what was still running."""
import json,os,shutil,subprocess,sys
L=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");D=S+"light-turns/jobs/";rd=lambda p:open(p,"rb").read() if os.path.isfile(p) else None;N,*J=sys.argv[1:]
b=json.load(open(S+N+"/stage.json",encoding="utf8"))["bases"]
for j in J:
    c=[p for p in b if rd(S+N+"/tree/"+p)!=rd(S+j+"/tree/"+p)];[(os.makedirs(os.path.dirname(S+j+"/tree/"+p),exist_ok=True),shutil.copy2(S+N+"/tree/"+p,S+j+"/tree/"+p)) for p in c];print(j,"taken over:",[p[-46:] for p in c])
k=lambda *a:subprocess.run([sys.executable,"-I",L+"/light-keeper.py",*a],capture_output=True,text=True).stdout.strip()[-140:]
for n in [N,*J]:
    r=[json.load(open(D+f)) for f in sorted(os.listdir(D)) if f.startswith(n+"-") and f.endswith(".json")]
    if not r:print(n,"had no run");continue
    print(n,"|",k("drop",n) or "nothing waited","|",k("add",n,*r[-1]["tests"]))
q=L+"/types-queue.txt";l=[x for x in open(q,encoding="utf8").read().split("\n") if x and x!=N];l.insert(min(3,len(l)),N);open(q,"w",encoding="utf8").write("\n".join(l)+"\n");print("types:",l[:5])
