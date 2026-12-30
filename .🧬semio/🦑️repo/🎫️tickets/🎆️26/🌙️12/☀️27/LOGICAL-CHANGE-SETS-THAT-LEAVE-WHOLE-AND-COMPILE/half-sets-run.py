"""🏃️ Runs 🧩️half-sets on the hub and ends it when it holds over 200 MB for a minute, uses over 15 s of processor time in a pass (the first one excepted), or a pass takes over 4 minutes. Pid and highest numbers in half-sets-run.json. Usage: python3 -I half-sets-run.py <hours>"""
import json,os,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio";B=R+"/🗑️generated/half-sets/g1-server.beat.json";BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun");os.environ.update(BUN_RUNTIME_TRANSPILER_CACHE_PATH="0",GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false");p=subprocess.Popen(["nice","-n","5",BUN,R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️half-sets/🏃️run/📜️script.ts",R],cwd=R,stdin=subprocess.DEVNULL);S={"pid":p.pid,"started":time.strftime("%d %H:%M:%S"),"highest_mb":0,"longest_pass_ms":0,"passes":0,"halves":0};fat=0;seen=0;cpu0=0.0;end=time.time()+float(sys.argv[1])*3600;why="time over"
def seconds(x):
    q=0.0
    for a in x.replace("-",":").split(":"):q=q*60+float(a)
    return q
while time.time()<end and p.poll() is None:
    time.sleep(10);m=subprocess.run(["ps","-o","rss=,time=","-p",str(p.pid)],capture_output=True,text=True).stdout.split();mb=int(m[0])//1024 if m else 0;cpu=seconds(m[1]) if m else cpu0;fat=fat+1 if mb>200 else 0
    try:b=json.load(open(B))
    except(OSError,ValueError):b={}
    late=0
    if b.get("pid")==p.pid:
        late=time.time()-b["atMs"]/1000
        if b["passes"]!=seen:
            used=(cpu-cpu0)/max(1,b["passes"]-seen);first=seen==0;seen=b["passes"];cpu0=cpu;S.update(passes=seen,halves=b["halves"],error=b["error"],mode=b["mode"],last_pass_ms=b["passMs"],longest_pass_ms=max(S["longest_pass_ms"],b["passMs"]),cpu_of_a_pass=round(used,1),highest_cpu=max(S.get("highest_cpu",0),0 if first else round(used,1)))
            if used>15 and not first:why="over 15 s of processor time in a pass";break
    S.update(mb=mb,highest_mb=max(S["highest_mb"],mb),at=time.strftime("%d %H:%M:%S"));json.dump(S,open(C+"/half-sets-run.json","w"))
    if fat>5 or late>270:why="over 200 MB for a minute" if fat>5 else "a pass over 4 minutes";break
if p.poll() is None:p.terminate()
S["ended"]=why if p.poll() is None or why!="time over" else f"exit {p.poll()}";json.dump(S,open(C+"/half-sets-run.json","w"));print(S)
