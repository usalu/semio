"""🎟️ Runs one heavy command on the hub when one of the shared slots is free, so that several sessions together cannot starve the replica daemon. The session that holds the fewest slots comes first, then first come first served; the last slot opens only while the hub has EXTRA_FREE_MB to spare.
Usage: python3 -I hub-slot.py <session> <command> [arguments...]    Status: python3 -I hub-slot.py status    HUB_SLOT_FIRST=1 puts a command in front of all waiting ones, only on the word of the main session; the last slot is kept for such a command while one is waiting, otherwise anybody may use it. While the file `quiet` exists nothing starts, except with HUB_SLOT_QUIET_OK=1, also only on that word; the others keep their places and are skipped. The file `width` holds how many slots may be used at once (main session; without it all)."""
import fcntl,json,os,signal,subprocess,sys,time
os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
D=os.environ.get("HUB_SLOT_DIRECTORY") or os.path.expanduser("~/.local/share/semio/hub-slots");Q=D+"/queue";os.makedirs(Q,exist_ok=True);SLOTS=4;LONGEST=45;EXTRA_FREE_MB=8192;EXTRA_LOAD=float(os.environ.get('HUB_SLOT_EXTRA_LOAD') or 60)
RULE=f"RULE: one step per slot, {LONGEST} minutes at most; give the slot back between the steps of a chain; measurements only when nobody waits. (`since` is when it joined the queue.)"
def alive(pid):
    try: os.kill(pid,0);return True
    except ProcessLookupError: return False
    except PermissionError: return True
def waiting():
    rows=[]
    for name in sorted(n for n in os.listdir(Q) if not n.startswith(".")):
        if alive(int(name.split("-")[1])): rows.append(name)
        else:
            try: os.unlink(Q+"/"+name)
            except FileNotFoundError: pass
    return rows
def holders():
    counts={}
    for index in range(SLOTS):
        handle=held(index)
        if handle: handle.close();continue
        try: owner=json.loads(open(f"{D}/slot-{index}").read())["session"]
        except (OSError,ValueError,KeyError): continue
        counts[owner]=counts.get(owner,0)+1
    return counts
def fair(names):
    counts=holders()
    def rank(name):
        try: owner=json.loads(open(Q+"/"+name).read())["session"]
        except (OSError,ValueError,KeyError): owner=""
        return (not name.startswith("0-"),counts.get(owner,0),name)
    return sorted(names,key=rank)
def spare():
    if os.getloadavg()[1]>EXTRA_LOAD and not os.environ.get('HUB_SLOT_FIRST'): return False
    try: return json.loads(subprocess.run(["repo","capacity","status","--json","--summary"],capture_output=True,text=True,timeout=10).stdout)["availableMegabytes"]>=EXTRA_FREE_MB
    except (OSError,ValueError,KeyError,subprocess.TimeoutExpired): return False
def startable():
    names=fair(waiting())
    if not os.path.exists(D+"/quiet"): return names
    allowed=[]
    for name in names:
        try:
            if json.loads(open(Q+"/"+name).read()).get("quiet"): allowed.append(name)
        except (FileNotFoundError,ValueError): pass
    return allowed
def width():
    try: return max(1,min(SLOTS,int(open(D+"/width").read().split()[0])))
    except (OSError,ValueError,IndexError): return SLOTS
def held(index):
    handle=open(f"{D}/slot-{index}","a+")
    try: fcntl.flock(handle,fcntl.LOCK_EX|fcntl.LOCK_NB);return handle
    except BlockingIOError: handle.close();return None
def held_minutes(index): return (time.time()-os.path.getmtime(f"{D}/slot-{index}"))/60
def status():
    print(RULE)
    if os.path.exists(D+"/quiet"): print("QUIET, nothing starts:",open(D+"/quiet").read().strip())
    if width()<SLOTS: print(f"WIDTH: {width()} of {SLOTS} slots in use")
    for index in range(SLOTS):
        handle=held(index)
        if handle: handle.close();continue
        minutes=held_minutes(index)
        try: owner=json.loads(open(f"{D}/slot-{index}").read())["session"]
        except (ValueError,KeyError): owner="unknown"
        if minutes>LONGEST: print(f"TOO LONG: slot {index}, {owner}, running for {minutes:.0f} minutes, {len(waiting())} waiting")
    for index in range(SLOTS):
        handle=held(index)
        print(f"slot {index}:","free" if handle else open(f"{D}/slot-{index}").read().strip())
        if handle: handle.close()
    for name in waiting(): print("waiting:",open(Q+"/"+name).read())
if len(sys.argv)==2 and sys.argv[1]=="status": status();sys.exit(0)
if len(sys.argv)<3 or sys.argv[1].startswith("-"): print(__doc__);sys.exit(2)
session,command=sys.argv[1],sys.argv[2:];me=f"{0 if os.environ.get('HUB_SLOT_FIRST') else time.time_ns()}-{os.getpid()}"
note=json.dumps({"session":session,"pid":os.getpid(),"since":time.strftime("%H:%M:%S"),"command":" ".join(command)[:160],"quiet":bool(os.environ.get("HUB_SLOT_QUIET_OK"))},ensure_ascii=False)
open(Q+"/."+me,"w").write(note);os.rename(Q+"/."+me,Q+"/"+me);slot=None;told=0
try:
    while slot is None:
        if startable()[:1]==[me]:
            for index in range(min(width(),SLOTS if os.environ.get("HUB_SLOT_FIRST") or not any(n.startswith("0-") for n in waiting()) else SLOTS-1)):
                if index==SLOTS-1 and not spare(): break
                slot=held(index)
                if slot: break
        if slot is None:
            if time.time()-told>60: print(f"[hub-slot] waiting, place {waiting().index(me)+1}",flush=True);told=time.time()
            time.sleep(2)
finally: os.unlink(Q+"/"+me)
slot.seek(0);slot.truncate();slot.write(note);slot.flush();print("[hub-slot] started",flush=True)
child=subprocess.Popen(["nice","-n","10"]+command,start_new_session=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
def stop(number,frame):
    try: os.killpg(child.pid,signal.SIGTERM)
    except ProcessLookupError: pass
for number in (signal.SIGTERM,signal.SIGINT,signal.SIGHUP): signal.signal(number,stop)
code=child.wait();print(f"[hub-slot] ended with {code}",flush=True);sys.exit(code if code>=0 else 128-code)
