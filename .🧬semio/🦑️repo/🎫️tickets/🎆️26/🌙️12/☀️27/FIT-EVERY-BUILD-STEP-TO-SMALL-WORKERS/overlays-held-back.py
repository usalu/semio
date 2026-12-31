#!/usr/bin/env python3
"""⏯️ Runs the overlay clean-up with one overlay at a time at the lowest priority for processor and disk, and halts its whole process group while the machine is short: less than 700 MB of swap free or a load above 100. It goes on after two calm looks in a row. With OVERLAY_FROM=HH:MM it waits for that time today first; OVERLAY_GOAL is the free disk in GiB it stops at. Usage: overlays-held-back.py <minutes> [most overlays]"""
import datetime,os,re,signal,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
def say(t): print(datetime.datetime.now().strftime("%H:%M:%S"),t,flush=True)
def short():
    free=float(re.search(r"free = ([\d.]+)M",subprocess.run(["sysctl","-n","vm.swapusage"],capture_output=True,text=True).stdout)[1]);load=os.getloadavg()[0]
    return f"swap free {free:.0f} MB, load {load:.0f}" if free<700 or load>100 else None
at=os.environ.get("OVERLAY_FROM")
if at:
    say("waits for "+at)
    while datetime.datetime.now().strftime("%H:%M")<at: time.sleep(30)
while True:
    why=short()
    if not why: break
    say("waits to begin: "+why);time.sleep(60)
child=subprocess.Popen(["nice","-n","19",BUN,T+"/overlays-two-lanes.ts","run",*sys.argv[1:]],start_new_session=True,env={**os.environ,"OVERLAY_SINGLE":"1","OVERLAY_LOAD":"100","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"})
def group(s):
    try: os.killpg(child.pid,s)
    except ProcessLookupError: pass
def over(*_): group(signal.SIGCONT);group(signal.SIGTERM);sys.exit(143)
signal.signal(signal.SIGTERM,over);signal.signal(signal.SIGINT,over);halted=False;calm=0
while child.poll() is None:
    time.sleep(8);why=short()
    if why: calm=0
    else: calm+=1
    if why and not halted: group(signal.SIGSTOP);halted=True;say("halted: "+why)
    elif halted and calm>=2: group(signal.SIGCONT);halted=False;say("goes on")
say(f"ended with {child.returncode}");sys.exit(child.returncode)
