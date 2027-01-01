"""🎟️ Which of the lock watcher's ready locks nobody else's unsent work needs: lays them as check-only stages of 30, asks own-texts.py and locks-others-need.py of fast-landings, and writes the free workspaces to 🗑️generated/locks-free.txt, the others with their reason to locks-that-wait-2027-01-01.md (rule of the coordinating session, 1 January, 02:53). Lands nothing. Usage, from the checkout root: python3 -I free-locks.py"""
import collections,glob,hashlib,json,os,re,shutil,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));F=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/";K=".cache/f/lock-watch";H=os.path.expanduser("~/.local/share/semio/");sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;lock=lambda w:"Cargo.lock" if w in(".","") else w+"/Cargo.lock"
R={w:v["judged"] for w,v in json.load(open(K+"/state.json"))["workspaces"].items() if (v.get("judged") or {}).get("verdict")=="accepted" and sha(lock(w))==v["judged"]["base"]};R.pop("✏️s",None);W=sorted(R);free=[];wait={};print(len(W),"ready",flush=True)
for i in range(0,len(W),30):
    n=f"locks-sorting-{i//30+1}-CHECK-ONLY-stage";S=H+n;shutil.rmtree(S,ignore_errors=True);part=W[i:i+30]
    for w in part:p=S+"/tree/"+lock(w);os.makedirs(os.path.dirname(p),exist_ok=True);shutil.copyfile(K+"/offers/"+R[w]["sum"],p)
    json.dump({"version":1,"id":n[:-6],"lane":"agent","title":"check only","after":[],"deletes":[],"bases":{lock(w):R[w]["base"] for w in part}},open(S+"/stage.json","w"),ensure_ascii=False)
    o=subprocess.run([sys.executable,"-I",F+"own-texts.py",n],capture_output=True,text=True);out=D+f"/🗑️generated/own-texts-{i//30+1}.txt";open(out,"w").write(o.stdout)
    r=subprocess.run([sys.executable,"-I",F+"locks-others-need.py",n,out],capture_output=True,text=True);seen=set()
    for l in r.stdout.split("\n"):
        for w in part:
            if lock(w) in l and re.search(r"(^|[\s|])"+re.escape(lock(w))+r"($|[\s|:])",l):
                seen.add(w)
                if re.search(r"\bfree\b",l):free.append(w)
                elif re.search(r"\bwaits\b",l):wait[w]=l.replace(lock(w),"").strip()
    for w in part:
        if w not in free and w not in wait:wait[w]="not judged by the program"
    print(time.strftime("%T"),n,"own-texts exit",o.returncode,o.stdout.strip().split("\n")[-1][:160],"| free",sum(w in free for w in part),"waits",sum(w in wait for w in part),(r.stderr or "")[-200:],flush=True);shutil.rmtree(S,ignore_errors=True)
free=[w for w in free if w not in wait];open(D+"/🗑️generated/locks-free.txt","w",encoding="utf8").write("\n".join(free))
json.dump(wait,open(D+"/🗑️generated/locks-wait-full.json","w",encoding="utf8"),ensure_ascii=False)
open(D+"/locks-that-wait-2027-01-01.md","w",encoding="utf8").write(f"# Locks that wait for another Mac's unsent work (1 January, {time.strftime('%H:%M')})\n\n{len(free)} free, {len(wait)} wait.\n\n## Free\n\n"+"".join(f"- {w}\n" for w in free)+"\n## Waiting\n\n| Workspace | Why |\n|---|---|\n"+"".join(f"| {w} | {t.replace('|','/')} |\n" for w,t in sorted(wait.items())))
print(len(free),"free:",free)
