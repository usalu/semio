"""🪝️ Rings when a sync on a paused Mac hangs: files wait (`queue.incoming` of its attestation) and its progress mark (`progressMs` of its activity) has not moved for <minutes>, seen twice a minute apart. A sync that is off on purpose never rings (`OFF`, or `sync-paused`; the published stage of a paused sync also says `pause` or `fleet`); an idle one (nothing waits) neither. It also rings when a pause of the healers is gone, changed or ends within 45 minutes, and when a healer's order other than `held` is recorded for one of these Macs (a Mac that wakes its own stopped programs, `self-resume`, is no such order). Reads only. Then: look, secure, tell the coordinating session; no reset. Usage: hang-bell.py <minutes> <hours> <g1-m01>…"""
import glob,json,os,sys,time
lim,end,M=float(sys.argv[1])*60000,time.time()+float(sys.argv[2])*3600,sys.argv[3:];B="/Users/Shared/semio-store/v1/";O=B+"origins/";T=lambda ms:time.strftime("%T",time.localtime(ms/1000));J=lambda p:json.load(open(p));since=time.time()*1000;OFF={"g1-m02","g1-m03","g1-m06","g1-m08","g1-m11","g1-m12","g1-m17","g1-m20","g1-m22"};first={};pos={f:os.path.getsize(f) for f in glob.glob(B+"fleet/heal/audit/*.jsonl") if "/._" not in f};ring=[]
print(time.strftime("%T"),"watching",len(M),"Macs",flush=True)
while time.time()<end and not ring:
    now=time.time()*1000
    for m in M:
        try:
            a,q=J(O+m+"/activity.json"),J(O+m+"/attest.json")["queue"].get("incoming") or 0;bad=m not in OFF and a.get("stage")!="sync-paused" and q>0 and now-(a.get("progressMs") or now)>lim and now-a["wallMs"]<600000
            if bad and m in first and now-first[m]>55000:ring.append(f"{m} HANGS: {q} files wait, no progress since {T(a['progressMs'])}, stage {a.get('stage')}")
            elif bad:first.setdefault(m,now)
            else:first.pop(m,None)
        except(OSError,ValueError,KeyError):pass
        try:
            l=J(B+"fleet/heal/leases/"+m+".json")
            if l.get("holder")!="paused-by-the-user":ring.append(f"{m} PAUSE CHANGED: held by {l.get('holder')} for {l.get('action')}")
            elif l["untilMs"]-now<2700000:ring.append(f"{m} PAUSE ENDS at {T(l['untilMs'])}: it needs the user's word to be renewed");break
        except OSError:ring.append(f"{m} PAUSE IS GONE")
        except ValueError:pass
    for f in glob.glob(B+"fleet/heal/audit/*.jsonl"):
        if "/._" in f:continue
        n=os.path.getsize(f);o=pos.get(f,0)
        if n>o:
            with open(f,"rb") as h:h.seek(o);t=h.read(n-o)
            pos[f]=o+t.rfind(b"\n")+1
            for x in t.split(b"\n"):
                try:e=json.loads(x)
                except ValueError:continue
                if e.get("peer") in M and e.get("outcome") in("started","done","failed") and e.get("action")!="wake" and not(e.get("healer")==e.get("peer") and e.get("action")=="self-resume"):ring.append(f"{e['peer']} HEALER ACTS despite the pause: {e.get('healer')} {e.get('action')} {e.get('outcome')} {T(e['atMs'])}")
    if not ring:time.sleep(20)
print(time.strftime("%T"),"RING" if ring else "time is over",*ring[:8],sep="\n  ")
