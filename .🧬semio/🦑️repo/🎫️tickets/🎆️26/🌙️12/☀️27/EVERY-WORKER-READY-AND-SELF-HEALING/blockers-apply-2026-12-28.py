"""✅️ Writes the decisions of `blockers-plan.py` with the native `repo blocker` command, three at a time; what is already in blockers-applied-2026-12-28.jsonl is skipped, so a second run continues. Usage: python3 blockers-apply.py <plan file in the generated folder>"""
import os;os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
import json,os,subprocess,sys,threading,time
from concurrent.futures import ThreadPoolExecutor
H=os.path.dirname(os.path.abspath(__file__)); ROOT=os.path.abspath(H+"/../../../../../../.."); LOG=f"{H}/blockers-applied-2026-12-28.jsonl"; lock=threading.Lock(); t0=time.time()
seen={json.loads(l)["id"] for l in open(LOG)} if os.path.exists(LOG) else set()
plan=[p for p in json.load(open(f"{H}/🗑️generated/{sys.argv[1]}")) if p["decision"]!="keep" and p["id"] not in seen]
def one(p):
    common=["--agent","worker-readiness","--ticket","26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING"]
    act=["resolve",p["id"],"--resolution",p["note"]] if p["decision"]=="resolve" else ["triage",p["id"],"--decision",p["decision"],"--note",p["note"],*(["--priority","p1"] if p["decision"]=="accepted" else []),*(["--duplicate-of",p.get("main","g1-m15-482")] if p["decision"]=="duplicate" else [])]
    r=subprocess.run(["nice","-n","10","repo","blocker",*act,*common],cwd=ROOT,capture_output=True,text=True)
    with lock:
        if r.returncode==0: open(LOG,"a").write(json.dumps(p,ensure_ascii=False)+"\n")
        else: print(p["id"],p["decision"],r.returncode,(r.stderr or r.stdout)[:200],flush=True)
    return r.returncode==0
with ThreadPoolExecutor(3) as pool: done=sum(pool.map(one,plan))
print(f"{done} of {len(plan)} written in {time.time()-t0:.0f} s")
