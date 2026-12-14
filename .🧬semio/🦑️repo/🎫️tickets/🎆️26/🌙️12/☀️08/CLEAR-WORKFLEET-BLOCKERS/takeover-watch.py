"""🛫️ Watches workers take a new native and measures their catch-up: takeover-watch.py <bun> <native sha prefix> <minutes> <origin ...>."""
import json,os,subprocess,sys,time
bun,sha,minutes,origins=sys.argv[1],sys.argv[2],float(sys.argv[3]),sys.argv[4:]
gate=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs"); store="/Users/Shared/semio-store/v1/origins/"
def status(origin):
    try: return json.loads(subprocess.run([bun,gate,"call",origin,"status"],capture_output=True,text=True,timeout=60).stdout)["result"]
    except Exception: return {}
def load(origin,name):
    try: return json.load(open(f"{store}{origin}/{name}.json"))
    except Exception: return {}
end=time.time()+minutes*60; taken={}; server=load("g1-server","attest").get("code")
while time.time()<end:
    now=load("g1-server","attest"); stamp=time.strftime("%H:%M:%S")
    if now.get("code")!=server: server=now.get("code"); print(stamp,"g1-server now attests",str(server)[:12],"sync",now.get("sync"),flush=True)
    line=[]
    for origin in origins:
        state=status(origin); boot=state.get("boot") or {}; act=load(origin,"activity"); held=str((boot.get("gate") or {}).get("sha256") or "")[:8]
        if held==sha[:8] and origin not in taken: taken[origin]=time.time(); print(stamp,origin,"took",held,flush=True)
        beat=((boot.get("facts") or {}).get("beat") or {})
        line.append(f"{origin[3:]}:{held[:4] or '-'} {act.get('stage')} {act.get('done')}/{act.get('total')} turns {beat.get('turns')} free {(state.get('diskFreeBytes') or 0)/2**30:.1f}")
    print(stamp," | ".join(line),flush=True); time.sleep(45)
