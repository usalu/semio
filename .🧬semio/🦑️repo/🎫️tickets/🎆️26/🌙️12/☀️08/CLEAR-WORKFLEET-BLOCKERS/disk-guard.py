"""🛟️ Restarts the replica of a worker whose disk is about to fill, only while its daemon has run for a minute (a starting worker is never disturbed): disk-guard.py <bun> <minutes> <floorGiB> <maxRestarts> <origin ...>."""
import json,os,subprocess,sys,time
bun,minutes,floor,limit,origins=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),int(sys.argv[4]),sys.argv[5:]
gate=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs")
def call(origin,verb):
    try: return json.loads(subprocess.run([bun,gate,"call",origin,verb],capture_output=True,text=True,timeout=60).stdout).get("result") or {}
    except Exception as error: return {"error":str(error)[:80]}
count={origin:0 for origin in origins}; end=time.time()+minutes*60
while time.time()<end:
    for origin in origins:
        state=call(origin,"status"); free=state.get("diskFreeBytes"); boot=state.get("boot") or {}
        beat=((boot.get("facts") or {}).get("beat") or {}); daemon=boot.get("daemon") or {}
        if free is None or free/2**30>=floor or count[origin]>=limit: continue
        if (boot.get("state") or {}).get("phase")!="running" or not daemon.get("alive") or (beat.get("startedAgeMs") or 0)<60000: continue
        count[origin]+=1; answer=call(origin,"restart-replica"); time.sleep(12); after=call(origin,"status").get("diskFreeBytes")
        print(time.strftime("%H:%M:%S"),origin,f"free {free/2**30:.2f} -> {(after or 0)/2**30:.2f} GiB","restart",count[origin],json.dumps(answer)[:120],flush=True)
        if count[origin]==limit: print(time.strftime("%H:%M:%S"),origin,"restart limit reached",flush=True)
    time.sleep(10)
print("guard ended",json.dumps(count))
