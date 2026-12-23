#!/usr/bin/env python3
"""Submits one fleet operation when this machine's replica cut is fresh. All callers take turns: only one looks for a worker at a time, because parallel lookups all time out.
Usage: fleet-when-fresh.sh <repo fleet run arguments...>   e.g. --on any --headroom=2500 --seconds=900 --language=en test-file <path>"""
import fcntl,hashlib,json,os,pathlib,subprocess,sys,time
root=pathlib.Path(subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip())
os.chdir(root)
locks=root/".cache/f/mesh-turns"; locks.mkdir(parents=True,exist_ok=True)
arguments=sys.argv[1:]
if any("io-mesh" in word for word in arguments) and not os.environ.get("MESH_COORDINATOR"): print("The coordinator runs the whole mesh check. For your open cells run: python3 <ticket>/mesh-matrix.py | grep <artifact>"); sys.exit(64)
if not any(word.startswith("--headroom") for word in arguments): arguments=["--headroom=3000",*arguments]
print("Waiting for a turn: one submission at a time from this machine. Run this in the background and keep writing.",flush=True)
same=open(locks/hashlib.sha256("\0".join(arguments).encode()).hexdigest()[:16],"w")
try: fcntl.flock(same,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: print("the same operation is already waiting or running from this machine; not submitted again"); sys.exit(75)
def fresh():
    try: return time.time()-json.loads((root/".cache/f/replica-cut.json").read_text())["wallMs"]/1000<=20
    except (OSError,ValueError,KeyError): return False
retry=("no-cut","no live replica cut","no worker could take","Fleet observation exceeded")
end=time.time()+3600
turn=open(locks/"turn","w")
while time.time()<end:
    fcntl.flock(turn,fcntl.LOCK_EX)
    while not fresh() and time.time()<end: time.sleep(1)
    if time.time()>=end: break
    child=subprocess.Popen(["repo","fleet","run",*arguments],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors="replace")
    missed=False; choosing=False
    for line in child.stdout:
        print(line,end="",flush=True)
        missed=missed or any(word in line for word in retry)
        if choosing: fcntl.flock(turn,fcntl.LOCK_UN)
        choosing=choosing or "choosing the worker" in line
    code=child.wait(); fcntl.flock(turn,fcntl.LOCK_UN)
    if not missed: sys.exit(code)
    print(time.strftime("%T"),"not taken, waiting for another turn",flush=True); time.sleep(5)
print("no submission got through within 60 minutes"); sys.exit(75)
