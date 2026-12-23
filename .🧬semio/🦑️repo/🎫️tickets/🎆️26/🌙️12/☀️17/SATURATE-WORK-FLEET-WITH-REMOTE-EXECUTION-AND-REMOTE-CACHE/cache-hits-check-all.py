"""🧺️ Runs `repo land check` on prepared stages one after another on this machine, under the stop rules, and records per stage every gate line and the peak physical footprint during the type check.
Usage (from the checkout root): python3 -I cache-hits-check-all.py <out-directory> <label>=<stage-directory>...
Before each check it waits for normal memory pressure, 32 GiB free, a memory guard outside danger and no other check. It ends a running check (whole tree) at pressure 4, after 3 minutes of pressure 2 with swap-outs rising, at guard danger or below 32 GiB free, then continues with the next. Nothing starts or runs after CHECK_UNTIL (HH:MM, default 09:00)."""
import ctypes,datetime,json,os,re,shutil,signal,subprocess,sys,time
out=sys.argv[1]; hour,minute=map(int,os.environ.get("CHECK_UNTIL","09:00").split(":")); deadline=datetime.datetime.now().replace(hour=hour,minute=minute,second=0,microsecond=0)
libc=ctypes.CDLL(None)
def footprint(pid):
    buffer=(ctypes.c_uint8*256)()
    return int.from_bytes(bytes(buffer[72:80]),"little") if libc.proc_pid_rusage(pid,2,ctypes.byref(buffer))==0 else 0
def text(*command): return subprocess.run(command,capture_output=True,text=True).stdout
def pressure(): return int(text("sysctl","-n","kern.memorystatus_vm_pressure_level"))
def swapouts(): return int(next(l for l in text("vm_stat").splitlines() if l.startswith("Swapouts")).split()[-1].rstrip("."))
def guard():
    try: return json.load(open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json"))["level"]
    except (OSError,ValueError,KeyError): return "unknown"
def free(): return shutil.disk_usage("/private/tmp").free/2**30
def tree(root):
    rows=[l.split() for l in text("ps","-axo","pid=,ppid=").splitlines()]; found=[root]
    for parent in found: found+=[int(p) for p,pp in rows if int(pp)==parent]
    return found
warned=[None]
def unfit():
    level=pressure()
    if level!=2: warned[0]=None
    elif warned[0] is None: warned[0]=(time.time(),swapouts())
    elif time.time()-warned[0][0]>180:
        now=swapouts()
        if now>warned[0][1]: return "memory pressure 2 for 3 minutes with swap-outs rising"
        warned[0]=(time.time(),now)
    if level>=4: return "memory pressure "+str(level)
    if guard()=="danger": return "memory guard reports danger"
    if free()<32: return f"{free():.1f} GiB free"
def row(**values):
    with open(out+"/checks.jsonl","a") as sink: sink.write(json.dumps({"at":time.strftime("%H:%M:%S"),**values},ensure_ascii=False)+"\n")
def over(): return datetime.datetime.now()>=deadline
for label,stage in (argument.split("=",1) for argument in sys.argv[2:]):
    while not over() and (pressure()!=1 or guard()=="danger" or free()<32 or not os.environ.get("ALLOW_PARALLEL") and subprocess.run(["pgrep","-f","^[^ ]*repo land check "],capture_output=True).returncode==0): time.sleep(15)
    if over(): row(kind="deadline",stage=label); break
    log=f"{out}/check-{label}.log"; peak={"treeMegabytes":0,"processMegabytes":0,"command":""}; stopped=None; began=time.time(); warned[0]=None
    row(kind="start",stage=label,availableSwap=text("sysctl","-n","vm.swapusage").strip())
    with open(log,"w") as sink:
        run=subprocess.Popen(["nice","-n","15","repo","land","check",stage,"--language=en"],stdout=sink,stderr=subprocess.STDOUT)
        while run.poll() is None:
            time.sleep(2)
            seen=open(log,errors="replace").read()
            pids=tree(run.pid)
            if "Gate typecheck" in seen and not re.search(r"^typecheck: (passed|FAILED|not verified|skipped)",seen,re.M):
                sizes={pid:footprint(pid) for pid in pids}; total=sum(sizes.values())//2**20; top=max(sizes,key=sizes.get)
                peak["treeMegabytes"]=max(peak["treeMegabytes"],total)
                if sizes[top]//2**20>peak["processMegabytes"]: peak.update(processMegabytes=sizes[top]//2**20,command=text("ps","-o","command=","-p",str(top)).strip()[-160:])
            stopped="deadline" if over() else unfit()
            if stopped:
                for pid in tree(run.pid):
                    try: os.kill(pid,signal.SIGKILL)
                    except ProcessLookupError: pass
                run.wait()
    seen=open(log,errors="replace").read()
    gates=[l[:200] for l in seen.splitlines() if re.match(r"^[a-z-]+: (passed|FAILED|skipped|not verified|no fleet worker)",l)]
    row(kind="end",stage=label,exit=run.returncode,stopped=stopped,seconds=round(time.time()-began),typecheckPeak=peak,gates=gates)
    if over(): break
row(kind="done")
