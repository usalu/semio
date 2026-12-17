"""🔂 Orders one directed restart (plain, or `--mode=rebaseline` for a receive-only content compare of the whole tree) per origin once it caught up (incoming queue at most `limit`) while its sidecars record is stale, so a native daemon that opened its supervision on a stale topology starts its sidecars."""
import json,os,random,sys,time
mode=next((a[7:] for a in sys.argv if a.startswith("--mode=")),None);args=[a for a in sys.argv[1:] if not a.startswith("--mode=")]
store,limit,origins=args[0],int(args[1]),args[2:]
root=os.path.join(store,"v1","origins");done=set()
def read(o,f):
    try:return json.load(open(os.path.join(root,o,f)))
    except Exception:return None
while len(done)<len(origins):
    now=int(time.time()*1000)
    for o in origins:
        if o in done:continue
        a=read(o,"attest.json") or {};queue=(a.get("queue") or {}).get("incoming");sc=os.path.join(root,o,"sidecars.json")
        stale=not os.path.exists(sc) or now-os.path.getmtime(sc)*1000>600_000
        if queue is not None and queue<=limit and stale:
            f=os.path.join(root,o,"supervisor-restart.json");prev=read(o,"supervisor-restart.json") or {}
            seq=max(now//1000,prev.get("sequence",0)+1)
            body={"version":1,"originId":o,"by":"heal-g1-server","sequence":seq,"wallMs":now,"reason":f"{o}: caught up on current native code but its daemon opened its supervision on a stale topology, so it runs without sidecars; restarting so the fleet mesh starts.","drainMs":5000,**({"mode":mode} if mode else {})}
            tmp=f"{f}.{os.getpid()}.{random.randrange(1<<32):08x}.tmp";open(tmp,"w").write(json.dumps(body,separators=(",",":")));os.rename(tmp,f)
            print(time.strftime("%H:%M"),o,"restart",seq,flush=True);done.add(o)
        elif not stale:done.add(o);print(time.strftime("%H:%M"),o,"sidecars fresh",flush=True)
    time.sleep(60)
