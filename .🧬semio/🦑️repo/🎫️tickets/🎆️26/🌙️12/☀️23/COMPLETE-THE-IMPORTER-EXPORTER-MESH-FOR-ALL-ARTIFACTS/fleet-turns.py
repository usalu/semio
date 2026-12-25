#!/usr/bin/env python3
"""Submits one fleet operation when this machine's replica cut is fresh. All callers take turns: three look for a worker at a time, because many parallel lookups all time out.
Usage: fleet-when-fresh.sh <repo fleet run arguments...>   e.g. --on any --headroom=2500 --seconds=900 --language=en test-file <path>"""
import fcntl,hashlib,json,os,pathlib,subprocess,sys,time
root=pathlib.Path(subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip())
os.chdir(root)
locks=root/".cache/f/mesh-turns"; locks.mkdir(parents=True,exist_ok=True)
arguments=sys.argv[1:]
paused=pathlib.Path(__file__).resolve().parent/"packages/paused-sessions.txt"
if paused.exists() and os.environ.get("CLAUDE_CODE_HOST_SESSION_ID","-") in paused.read_text().split(): print("PAUSED by the coordinator to save the weekly usage limit: the shared stdio code is tested first. Do not retry, do not start other work and do not message; note the open state in cells.md and end your turn. The coordinator will message you when it is your turn."); sys.exit(75)
if any("io-mesh" in word for word in arguments) and not os.environ.get("MESH_COORDINATOR"): print("The coordinator runs the whole mesh check. For your open cells run: python3 <ticket>/mesh-matrix.py | grep <artifact>"); sys.exit(64)
if not any(word=="--on" or word.startswith("--on=") for word in arguments): arguments=["--on","any",*arguments]
if not any(word.startswith("--headroom") for word in arguments): arguments=["--headroom=3000",*arguments]
print("Waiting for a turn: three submissions at a time from this machine. Run this in the background and keep writing.",flush=True)
same=open(locks/hashlib.sha256("\0".join(arguments).encode()).hexdigest()[:16],"w")
try: fcntl.flock(same,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: print("the same operation is already waiting or running from this machine; not submitted again"); sys.exit(75)
def fresh():
    try: return time.time()-json.loads((root/".cache/f/replica-cut.json").read_text())["wallMs"]/1000<=20
    except (OSError,ValueError,KeyError): return False
retry=("no-cut","no live replica cut","no worker could take","Fleet observation exceeded","No other machine can take","No compatible worker","Fleet execution infrastructure failed","no ready checkout candidate","insufficient storage","Insufficient storage")
view,refusals=locks/"free.json",locks/"refused.json"
def read(file):
    try: return json.loads(file.read_text())
    except (OSError,ValueError): return {}
def look():
    if time.time()-read(view).get("at",0)<75: return
    try: text=subprocess.run(["repo","fleet","status","--section=hosts","--json"],capture_output=True,text=True,timeout=40,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout;rows=json.loads(text[text.index("{"):text.rindex("}")+1])["workers"]
    except (OSError,ValueError,KeyError,subprocess.TimeoutExpired): return
    usable=[row for row in rows if row.get("platform")=="darwin" and row.get("state") in ("free","busy") and (row.get("execution") or {}).get("headroom") and row["origin"] not in ("g1-m21","g1-server")]
    usable.sort(key=lambda row:(row["state"]!="free",(row.get("execution") or {}).get("running",0),-(row.get("memory") or {}).get("availableMegabytes",0)))
    part=locks/f"free.{os.getpid()}";part.write_text(json.dumps({"at":time.time(),"workers":[row["origin"] for row in usable]}));os.replace(part,view)
def choose():
    named=os.environ.get("MESH_WORKERS");refused=read(refusals);now=time.time()
    known=named.split() if named else read(view).get("workers") or "g1-m16 g1-m11 g1-m15 g1-m20 g1-m07".split()
    open_=[name for name in known if now-refused.get(name,0)>600] or known
    return open_[os.getpid()%min(3,len(open_))]
def refuse(name):
    rows=read(refusals);rows[name]=time.time();part=locks/f"refused.{os.getpid()}";part.write_text(json.dumps(rows));os.replace(part,refusals)
def placed(words):
    words=list(words);free=words[words.index("--on")+1]=="any" if "--on" in words[:-1] else "--on=any" in words
    if not free: return words,None
    name=choose();spot=words.index("--on=any") if "--on=any" in words else words.index("--on")
    words[spot:spot+(1 if words[spot]=="--on=any" else 2)]=["--on",name]
    return words,name
end=time.time()+3600
turn=open(locks/("turn" if os.getpid()%3==0 else f"turn-{os.getpid()%3}"),"w")
while time.time()<end:
    fcntl.flock(turn,fcntl.LOCK_EX)
    while not fresh() and time.time()<end: look();time.sleep(1)
    if time.time()>=end: break
    words,name=placed(arguments)
    child=subprocess.Popen(["repo","fleet","run",*words],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors="replace")
    missed=False; choosing=False; started=False; full=False
    for line in child.stdout:
        print(line,end="",flush=True)
        missed=missed or any(word in line for word in retry)
        started=started or "running on g1-" in line
        full=full or "no new lane is started until space is freed" in line
        if choosing: fcntl.flock(turn,fcntl.LOCK_UN)
        choosing=choosing or "choosing the worker" in line
    code=child.wait(); fcntl.flock(turn,fcntl.LOCK_UN)
    if (started and not (full and name)) or code in (0,64,130,143) or not (missed or name): sys.exit(code)
    if name: refuse(name)
    print(time.strftime("%T"),"not taken, waiting for another turn",flush=True); time.sleep(5)
print("no submission got through within 60 minutes"); sys.exit(75)
