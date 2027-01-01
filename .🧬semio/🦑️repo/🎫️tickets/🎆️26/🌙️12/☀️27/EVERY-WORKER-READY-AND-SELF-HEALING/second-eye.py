"""👀️ The second pair of eyes while the sealed copy of the new sync program lies in the store: every 20 seconds it reads which program each Mac names (`code`, `daemonDigest` and the code it waits for). Writes when the copy comes, goes or is not whole, and RING when a Mac other than the first names the sum, when the copy lies longer than <minutes>, or when the first Mac names it although no copy is there. Takes nothing away; that is `copy-in-the-store.py away <sum>` of change-sets, by hand. Ends at a ring or after <hours>. Usage: second-eye.py <sum> <first Mac> <minutes> <hours> [--store=<store>]"""
import json,os,sys,time
s,first,lim,end=sys.argv[1],sys.argv[2],float(sys.argv[3])*60,time.time()+float(sys.argv[4])*3600;V=next((a[8:] for a in sys.argv if a.startswith("--store=")),"/Users/Shared/semio-store")+"/v1/";C=V+"bootstrap/code/"+s;assert len(s)==64
say=lambda *a:print(time.strftime("%T"),*a,flush=True);was=None;since=None
def names():
    r={}
    for m in os.listdir(V+"origins"):
        try:a=json.load(open(V+"origins/"+m+"/attest.json"));r[m]=(a.get("code"),a.get("daemonDigest"),(a.get("pending") or {}).get("code"))
        except(OSError,ValueError):pass
    return r
while time.time()<end:
    there=os.path.isdir(C);n=names();who=sorted(m for m,x in n.items() if s in x);now=(there,tuple(who))
    if now!=was:say("copy","there" if there else "not there","| naming it:",", ".join(who) or "nobody",f"| {len(n)} Macs read");was=now
    since=(since or time.time()) if there else None
    other=[m for m in who if m!=first]
    if other:say("RING another Mac names the sum:",", ".join(other));break
    if since and time.time()-since>lim:say("RING the copy lies there for more than",int(lim/60),"minutes; first Mac names it:",first in who);break
    if first in who and not there:say("RING",first,"runs it, but no copy is in the store");break
    time.sleep(float(next((a[8:] for a in sys.argv if a.startswith("--every=")),20)))
else:say("time is over")
