"""🧠️ Runs one `repo land check <stage>` on this machine at low priority, starting only at normal memory pressure, and ends its whole process tree at pressure 4, after 3 minutes of pressure 2 with swap-outs rising, when the memory guard reports danger or below 32 GiB free."""
import json,os,shutil,signal,subprocess,sys,time
stage,log=sys.argv[1],sys.argv[2]
def tree(pid):
    kids=subprocess.run(["pgrep","-P",str(pid)],capture_output=True,text=True).stdout.split()
    return [p for k in kids for p in tree(int(k))]+[pid]
def pressure(): return int(subprocess.run(["sysctl","-n","kern.memorystatus_vm_pressure_level"],capture_output=True,text=True).stdout)
def disk(): 
    free=shutil.disk_usage("/private/tmp").free/2**30
    return f"{free:.1f} GiB free" if free<32 else None
def guard(): 
    try: return json.load(open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json"))["level"]
    except (OSError,ValueError,KeyError): return "unknown"
def swapouts(): return int(next(l for l in subprocess.run(["vm_stat"],capture_output=True,text=True).stdout.splitlines() if l.startswith("Swapouts")).split()[-1].rstrip("."))
warned=None
def unfit():
    global warned
    level=pressure()
    if level!=2: warned=None
    elif warned is None: warned=(time.time(),swapouts())
    elif time.time()-warned[0]>180:
        now=swapouts()
        if now>warned[1]: return f"memory pressure 2 for over 3 minutes with swap-outs rising ({warned[1]} to {now})"
        warned=(time.time(),now)
    if level>=4: return f"memory pressure level {level}"
    if guard()=="danger": return "the memory guard reports danger"
    return disk()
if pressure()!=1 or unfit(): print("NOT STARTED, pressure",pressure(),"guard",guard(),disk() or "");sys.exit(75)
with open(log,"w") as out:
    run=subprocess.Popen(["nice","-n","15","repo","land","check",stage,"--language=en"],stdout=out,stderr=subprocess.STDOUT)
    while run.poll() is None:
        time.sleep(5)
        reason=unfit()
        if reason:
            for pid in tree(run.pid):
                try: os.kill(pid,signal.SIGKILL)
                except ProcessLookupError: pass
            run.wait();print("STOPPED,",reason,time.strftime("%H:%M:%S"));sys.exit(75)
print("exit",run.returncode,time.strftime("%H:%M:%S"));sys.exit(run.returncode)
